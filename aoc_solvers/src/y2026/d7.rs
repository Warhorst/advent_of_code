use std::collections::HashMap;

use proc_macros::from_regex;

pub fn solve_a(input: &str) -> String {
    let instructions = input
        .lines()
        .map(Instruction::from_regex)
        .map(|ins| (ins.get_target(), ins))
        .collect::<HashMap<_, _>>();

    let resolved = resolve(instructions.get("SHOVEL").unwrap(), &instructions);

    format!("{},{}", resolved.0, resolved.1)
}

pub fn solve_b(input: &str) -> String {
    // TODO possibly linear equations. So former years

    let instructions = input
        .lines()
        .map(Instruction::from_regex)
        .map(|ins| (ins.get_target(), ins))
        .collect::<HashMap<_, _>>();

    if instructions.len() < 10 {
        return "".into();
    }

    // let resolved = instructions
    //     .iter()
    //     .map(|(t, ins)| (t.clone(), resolve(ins, &instructions)))
    //     .collect::<HashMap<_, _>>();

    let resolved = resolve(instructions.get("X").unwrap(), &instructions);

    format!("{},{}", resolved.0, resolved.1)

    // let min_x = resolved.values().map(|(x, _)| x).min().unwrap();
    // let max_x = resolved.values().map(|(x, _)| x).max().unwrap();
    // let min_y = resolved.values().map(|(_, y)| y).min().unwrap();
    // let max_y = resolved.values().map(|(_, y)| y).max().unwrap();

    // println!("{min_x}, {max_x}, {min_y}, {max_y}");

    // 0
}

fn resolve(
    instruction: &Instruction,
    instructions: &HashMap<String, Instruction>,
) -> (isize, isize) {
    match instruction {
        Instruction::AtPos(_, x, y) => (*x, *y),
        Instruction::From(_, x_diff, y_diff, other) => {
            let ins = match instructions.get(other) {
                Some(ins) => ins,
                None => return (0, 0),
            };

            let resolved = resolve(ins, instructions);
            (resolved.0 + *x_diff, resolved.1 + *y_diff)
        }
        Instruction::Between(_, other_a, other_b) => {
            let ins_a = match instructions.get(other_a) {
                Some(ins) => ins,
                None => return (0, 0),
            };
            let ins_b = match instructions.get(other_b) {
                Some(ins) => ins,
                None => return (0, 0),
            };

            let (a_x, a_y) = resolve(ins_a, instructions);
            let (b_x, b_y) = resolve(ins_b, instructions);

            let (x, y) = ((a_x + b_x) / 2, (a_y + b_y) / 2);

            (x, y)
        }
    }
}

#[from_regex]
#[derive(Clone, Debug)]
enum Instruction {
    #[reg(r#"([A-Z]+) is at ([0-9]+),([0-9]+)"#)]
    AtPos(String, isize, isize),
    #[reg(r#"([A-Z]+) is ([-+][0-9]+),([-+][0-9]+) from ([A-Z]+)"#)]
    From(String, isize, isize, String),
    #[reg(r#"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)"#)]
    Between(String, String, String),
}

impl Instruction {
    fn get_target(&self) -> String {
        match self {
            Instruction::AtPos(t, _, _) => t,
            Instruction::From(t, _, _, _) => t,
            Instruction::Between(t, _, _) => t,
        }
        .clone()
    }
}
