use itertools::{Itertools, repeat_n};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn solve_a(input: &str) -> usize {
    input
        .lines()
        .map(Code::from)
        .map(min_instructions_for_code)
        .sum()
}

fn min_instructions_for_code(code: Code) -> usize {
    if code.num_unique_colors() <= 1 {
        return 1;
    }

    code.create_possible_full_codes()
        .par_bridge()
        .flat_map(|c| c.min_pattern_len())
        .min()
        .unwrap()
}

pub fn solve_b(input: &str) -> usize {
    let code = Code::from(input.lines().flat_map(|l| l.chars()).collect::<String>());

    for i in 1..code.0.len() {
        let pattern = Pattern::new(code.0.iter().take(i).copied());

        let map = pattern.check_agains_code(&code);

        let pattern_found = map.into_iter().all(|(i, set)| {
            if pattern.0[i] != '?' {
                // If the pattern is a color at this index, the code must only contain that color or only that
                // color an a placeholder
                (set.len() == 1 && set.contains(&pattern.0[i]))
                    || (set.len() == 2 && set.contains(&pattern.0[i]))
            } else {
                // If the pattern is a placeholder at this index, the code must contain only one character
                // or a question mark and one color
                set.len() == 1 || (set.len() <= 2 && set.contains(&'?'))
            }
        });

        if pattern_found {
            return i;
        }
    }

    0
}

struct Code(Vec<char>);

impl Code {
    fn num_unique_colors(&self) -> usize {
        self.0
            .iter()
            .filter(|&&c| c != '?')
            .collect::<HashSet<_>>()
            .len()
    }

    fn num_illegible(&self) -> usize {
        self.0.iter().filter(|&&c| c == '?').count()
    }

    fn create_possible_full_codes(&self) -> impl Iterator<Item = Code> {
        // Optimization: We can ignore colors that aren't already in the code
        let colors_in_code = COLORS
            .into_iter()
            .filter(|c| self.0.contains(c))
            .collect::<Vec<_>>();

        repeat_n(colors_in_code.into_iter(), self.num_illegible())
            .multi_cartesian_product()
            .map(|mut perm| {
                Code(
                    self.0
                        .iter()
                        .map(|&c| if c == '?' { perm.remove(0) } else { c })
                        .collect(),
                )
            })
    }

    fn min_pattern_len(&self) -> Option<usize> {
        // Optimization: The pattern can't be smaller than the number of colors in the code
        for i in self.num_unique_colors()..=self.0.len() {
            let pattern = &self.0[0..i];

            let repeats = (self.0.len() as f32 / i as f32).ceil() as usize;
            let code_str = self.0.iter().collect::<String>();
            let pattern_str = repeat_n(pattern, repeats)
                .flat_map(|s| s.iter())
                .collect::<String>();

            if pattern_str.starts_with(&code_str) {
                return Some(i);
            }
        }

        None
    }
}

impl From<&str> for Code {
    fn from(value: &str) -> Self {
        Code(value.chars().collect())
    }
}

impl From<String> for Code {
    fn from(value: String) -> Self {
        Code(value.chars().collect())
    }
}

struct Pattern(Vec<char>);

impl Pattern {
    fn new(chars: impl Iterator<Item = char>) -> Self {
        Pattern(chars.collect())
    }

    fn check_agains_code(
        &self,
        code: &Code,
    ) -> HashMap<usize, HashSet<char>> {
        let mut map = (0..self.0.len())
            .into_iter()
            .map(|i| (i, HashSet::new()))
            .collect::<HashMap<_, _>>();

        code.0.chunks(self.0.len()).for_each(|w| {
            w.iter().enumerate().for_each(|(i, &c)| {
                map.get_mut(&i).unwrap().insert(c);
            });
        });

        map
    }
}
