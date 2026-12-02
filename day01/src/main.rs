use std::{collections::HashMap};

use utils::read_list;

fn find_modes_prod(ids: &[i32], lt: fn(i32, i32) -> bool, min: i32) -> i32 {
    let mut counts = HashMap::new();

    for id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut max_counts = [min, min, min];
    let mut modes = [0, 0, 0];

    for (num, count) in counts {
        if lt(count, max_counts[0]) {
            continue;
        }

        if lt(max_counts[2], count) {
            max_counts[0] = max_counts[1];
            max_counts[1] = max_counts[2];
            max_counts[2] = count;

            modes[0] = modes[1];
            modes[1] = modes[2];
            modes[2] = *num;
        } else if lt(max_counts[1], count) {
            max_counts[0] = max_counts[1];
            max_counts[1] = count;

            modes[0] = modes[1];
            modes[1] = *num;
        } else {
            max_counts[0] = count;
            modes[0] = *num;
        }
    }

    modes[0] * modes[1] * modes[2]
}

fn main() {
    let ids = read_list();

    let result1 = find_modes_prod(&ids, |a, b| a <= b, 0);
    println!("Answer 1: {result1}");

    let result2 = find_modes_prod(&ids, |a, b| a >= b, i32::MAX);
    println!("Answer 2: {result2}");
}
