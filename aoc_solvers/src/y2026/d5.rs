use itertools::{Itertools, repeat_n};
use proc_macros::from_regex;
use std::{
    collections::{HashMap, HashSet, hash_map::Entry},
    iter::successors,
    ops::{Deref, DerefMut},
};

pub fn solve_a(input: &str) -> usize {
    let mut set = HashSet::<usize>::new();
    let commands = input
        .split(" ")
        .map(Command::from_regex)
        .collect::<Vec<_>>();

    (1..=3).for_each(|num_perm| {
        repeat_n(commands.iter(), num_perm)
            .multi_cartesian_product()
            .for_each(|comms| {
                let mut input = Input::default();
                comms.iter().for_each(|&&c| input.apply_command(c));

                set.insert(input.get_num());
            });
    });

    set.into_iter().sum()
}

pub fn solve_b(input: &str) -> usize {
    // TODO maybe make a graph out of it. I check (beginning at 0) by adding the states that are reachable. From there, I check
    // again for every command where I end up. If I reach a node I already were, return. If I reach a new node, try all commands

    // TODO does not work, takes forever and somehow uses a lot of RAM
    let commands = input
        .split(" ")
        .map(Command::from_regex)
        .collect::<Vec<_>>();

    let mut graph: HashMap<(usize, Command), usize> = HashMap::new();
    let input = Input::default();

    process_commands(input, &commands, &mut graph);

    graph.values().collect::<HashSet<_>>().into_iter().sum()

    // (1..=7)
    //     .flat_map(|num_perm| repeat_n(commands.iter(), num_perm).multi_cartesian_product())
    //     .par_bridge()
    //     .map(|comms| {
    //         let mut input = Input::default();
    //         comms.iter().for_each(|&&c| input.apply_command(c));
    //         input.get_num()
    //     })
    //     .collect::<HashSet<_>>()
    //     .into_iter()
    //     .sum()
}

fn process_commands(
    input: Input,
    commands: &[Command],
    graph: &mut HashMap<(usize, Command), usize>,
) {
    let mut queue = Vec::with_capacity(100000);

    commands.iter().for_each(|&com| queue.push((input, com)));

    while !queue.is_empty() {
        if queue.len() > 100000 {
            panic!()
        }

        let entry = queue.pop().unwrap();
        let input = entry.0;
        let com = entry.1;

        let current_num = input.get_num();
        let mut changed_input = input;
        changed_input.apply_command(com);

        if let Entry::Vacant(e) = graph.entry((current_num, com)) {
            e.insert(changed_input.get_num());

            if input.get_num() != changed_input.get_num() {
                commands
                    .iter()
                    .for_each(|&com| queue.push((changed_input, com)));
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Input([Option<usize>; 4]);

impl Input {
    fn apply_command(
        &mut self,
        command: Command,
    ) {
        match command {
            Command::Append(num) => self.append(num),
            Command::Mult(num) => self.set_num(self.get_num() * num),
            Command::Div(num) => self.set_num(self.get_num() / num),
            Command::Replace(a, b) => self.iter_mut().for_each(|n_opt| {
                if let Some(n) = *n_opt
                    && n == a
                {
                    *n_opt = Some(b)
                }
            }),
            Command::Oct => self.set_num(to_oct(self.get_num())),
            Command::Backsp => {
                let len = self.len();
                if len > 1 {
                    self[len - 1] = None;
                } else if self.get_num() != 0 {
                    self.set_num(0);
                }
            }
        }
    }

    fn len(&self) -> usize {
        self.iter().filter(|&n| n.is_some()).count()
    }

    fn clear(&mut self) {
        (0..4).for_each(|i| self[i] = None);
    }

    fn append(
        &mut self,
        num: usize,
    ) {
        let len = self.len();

        if self.get_num() == 0 {
            self[0] = Some(num)
        } else if self.len() < 4 {
            self[len] = Some(num);
        }
    }

    fn get_num(&self) -> usize {
        self.0
            .iter()
            .filter_map(|&n_opt| n_opt)
            .rev()
            .enumerate()
            .map(|(i, n)| (10usize.pow(i as u32)) * n)
            .sum()
    }

    fn set_num(
        &mut self,
        num: usize,
    ) {
        if num >= 10000 {
            return;
        }

        self.clear();
        digits(num).enumerate().for_each(|(i, n)| self[i] = Some(n));
    }
}

impl Default for Input {
    fn default() -> Self {
        Input([Some(0), None, None, None])
    }
}

impl Deref for Input {
    type Target = [Option<usize>; 4];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Input {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[from_regex]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Command {
    #[reg(r#"\[(\d)\]"#)]
    Append(usize),
    #[reg(r#"\[\*(\d)\]"#)]
    Mult(usize),
    #[reg(r#"\[/(\d)\]"#)]
    Div(usize),
    #[reg(r#"\[(\d)->(\d)\]"#)]
    Replace(usize, usize),
    #[reg(r#"\[oct\]"#)]
    Oct,
    #[reg(r#"\[bksp\]"#)]
    Backsp,
}

// TODO move to helpers
fn digits(n: usize) -> impl Iterator<Item = usize> {
    let start = 10usize.pow(n.checked_ilog10().unwrap_or(0));
    successors(Some(start), |&t| (t >= 10).then_some(t / 10)).map(move |t| (n / t) % 10)
}

fn to_oct(mut n: usize) -> usize {
    let mut res = 0;
    let mut i = 1;

    while n > 0 {
        res += (n % 8) * i;
        n /= 8;
        i *= 10;
    }

    res
}
