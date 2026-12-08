use std::io::{self, BufRead};

#[derive(Debug)]
struct ParseSeedParamsError;

fn read_seed_and_params() -> Result<(String, usize, usize), ParseSeedParamsError> {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    let seed = lines.next()
        .and_then(Result::ok)
        .and_then(|line| line.strip_prefix("Seed: ").map(str::to_string))
        .ok_or_else(|| ParseSeedParamsError)?;

    if seed.chars().any(|c| !c.is_ascii_lowercase()) {
        return Err(ParseSeedParamsError);
    }

    let start = lines.next()
        .and_then(Result::ok)
        .and_then(|line| line.strip_prefix("Password start: ")?.parse().ok())
        .ok_or_else(|| ParseSeedParamsError)?;

    let length = lines.next()
        .and_then(Result::ok)
        .and_then(|line| line.strip_prefix("Password length: ")?.parse().ok())
        .ok_or_else(|| ParseSeedParamsError)?;

    Ok((seed, start, length))
}

fn password(seed: &[u8], start: usize, length: usize) -> String {
    let mut step_ends = vec![seed.len()];
    for step in 1.. {
        let end = step_ends[step - 1] + step;
        step_ends.push(end);

        if end >= start + length {
            break;
        }
    }

    let find_step = |pos: usize| -> usize {
        let (mut left, mut right) = (0, step_ends.len());
        while left < right {
            let mid = (left + right) / 2;

            if pos < step_ends[mid] {
                right = mid
            } else {
                left = mid + 1
            }
        }
        right
    };

    let password_letter = |mut pos: usize| -> u8 {
        loop {
            let step = find_step(pos);
            if step == 0 {
                break;
            }
            pos = step - 1 + (step_ends[step] - 1 - pos);
        }
        seed[pos]
    };

    let bytes = (start - 1..start - 1 + length).map(password_letter).collect();
    String::from_utf8(bytes).unwrap()
}

fn main() {
    let (seed, start, length) = read_seed_and_params().expect("Could not read seed and/or parameters from input");
    
    let result1 = password(seed.as_bytes(), start, length);
    println!("Answer 1: {result1}");

    let result2 = password(seed.as_bytes(), start + 100000000000000, length);
    println!("Answer 2: {result2}");
}
