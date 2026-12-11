use std::{io::{self, BufRead}, vec};

#[derive(Debug)]
enum Assignment {
    Add(i64),
    Sub(i64)
}

#[derive(Debug)]
enum Instruction {
    Simple(Assignment),
    Less(Assignment, i64),
    Greater(Assignment, i64)
}

type Program = Vec<Instruction>;

fn read_program() -> Program {
    let stdin = io::stdin();
    let lines = stdin.lock().lines()
        .map(|line| line.expect("Failed to read line"));

    fn parse_instruction(line: String) -> Instruction {
        let rhs = line.strip_prefix("acc = ").expect("Instruction must start with 'acc = '");

        let (assign_str, cond) = rhs.split_once(" if ").unwrap_or_else(|| (rhs, ""));

        let assign = if let Some(num_str) = assign_str.strip_prefix("acc + ") {
            let num = num_str.parse().expect("Bad number format in '+' operation");
            Assignment::Add(num)

        } else if let Some(num_str) = assign_str.strip_suffix(" - acc") {
            let num = num_str.parse().expect("Bad number format in '-' operation");
            Assignment::Sub(num)

        } else {
            panic!("Unrecognizable assignment");
        };

        if cond.is_empty() {
            Instruction::Simple(assign)

        } else if let Some(num_str) = cond.strip_prefix("acc < ") {
            let num = num_str.parse().expect("Bad number format in '<' operation");
            Instruction::Less(assign, num)

        } else if let Some(num_str) = cond.strip_prefix("acc > ") {
            let num = num_str.parse().expect("Bad number format in '>' operation");
            Instruction::Greater(assign, num)

        } else {
            panic!("Unrecognizable instruction")
        }
    }

    lines.map(parse_instruction).collect()
}

fn run_program(program: &Program, initial_value: i64) -> i64 {
    let mut acc = initial_value;

    for inst in program {
        let assign = match inst {
            Instruction::Simple(assign) => assign,
            Instruction::Less(assign, literal) => {
                if acc < *literal { assign } else { continue; }
            },
            Instruction::Greater(assign, literal) => {
                if acc > *literal { assign } else { continue; }
            }
        };

        match assign {
            Assignment::Add(literal) => { acc += literal; },
            Assignment::Sub(literal) => { acc = literal - acc; }
        };
    }

    acc
}

type Range = (i64, i64, usize);

fn build_count_ranges(program: &Program) -> Vec<Range> {
    fn apply_assign(assign: &Assignment, ranges: Vec<Range>) -> Vec<Range> {
        match assign {
            &Assignment::Add(literal) => ranges.into_iter()
                .map(|(low, high, count)| (low.saturating_add(literal), high.saturating_add(literal), count))
                .filter(|(low, high, _)| low < high)
                .collect(),
            &Assignment::Sub(literal) => ranges.into_iter().rev()
                .map(|(low, high, count)| (literal.saturating_sub(high - 1), literal.saturating_sub(low - 1), count))
                .filter(|(low, high, _)| low < high)
                .collect(),
        }
    }

    fn split_ranges(ranges: Vec<Range>, limit: i64) -> (Vec<Range>, Vec<Range>) {
        let (mut left, mut right) = (vec![], vec![]);

        for (low, high, count) in ranges {
            if high <= limit {
                left.push((low, high, count));
            } else if low >= limit {
                right.push((low, high, count));
            } else {
                left.push((low, limit, count));
                right.push((limit, high, count));
            }
        }

        (left, right)
    }

    fn merge_ranges(mut ranges1: Vec<Range>, mut ranges2: Vec<Range>) -> Vec<Range> {
        let mut res = vec![];
        let (mut i, mut j) = (0, 0);

        while i < ranges1.len() && j < ranges2.len() {
            // This ensures (low1, high1) <= (low2, high2)
            if ranges1[i] > ranges2[j] {
                std::mem::swap(&mut ranges1, &mut ranges2);
                std::mem::swap(&mut i, &mut j);
            }

            let (low1, high1, count1) = ranges1[i];
            let (low2, high2, count2) = ranges2[j];
            
            if low1 < low2 {
                if high1 <= low2 {
                    res.push((low1, high1, count1));
                    i += 1;
                } else {  // low2 < high1
                    res.push((low1, low2, count1));
                    ranges1[i].0 = low2;
                }
            } else {  // low1 == low2
                res.push((low1, high1, count1 + count2));

                i += 1;
                if high1 < high2 {
                    ranges2[j].0 = high1
                } else {
                    j += 1;
                }
            }
        }

        res.extend_from_slice(&ranges1[i..]);
        res.extend_from_slice(&ranges2[j..]);

        res
    }

    let mut ranges = vec![(i64::MIN, i64::MAX, 1)];

    for inst in program {
        match inst {
            Instruction::Simple(assign) => {
                ranges = apply_assign(assign, ranges);
            },
            Instruction::Greater(assign, limit) => {
                let (left, right) = split_ranges(ranges, limit + 1);
                ranges = merge_ranges(left, apply_assign(assign, right));
            },
            Instruction::Less(assign, limit) => {
                let (left, right) = split_ranges(ranges, *limit);
                ranges = merge_ranges(apply_assign(assign, left), right);
            }
        }
    }

    ranges
}

fn count_possible_inputs(program: &Program, final_value: i64) -> usize {
    let count_ranges = build_count_ranges(program);
    
    for (low, high, count) in count_ranges {
        if low <= final_value && final_value < high {
            return count;
        }
    }

    0
}

fn main() {
    let program = read_program();

    let result1 = run_program(&program, 2026);
    println!("Answer 1: {result1}");

    let result2 = count_possible_inputs(&program, 2026);
    println!("Answer 2: {result2}");
}
