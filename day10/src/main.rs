use std::{collections::{BinaryHeap, HashMap, VecDeque}, io::{self, BufRead}};

type Region = Vec<Vec<u8>>;

fn read_regions() -> Vec<Region> {
    let stdin = io::stdin();
    let lines = stdin.lock().lines()
        .collect::<Result<Vec<_>, _>>()
        .expect("Failed to read lines from input");

    fn parse_region(lines: &[String]) -> Region {
        lines.iter().cloned()
            .map(String::into_bytes)
            .collect()
    }

    lines.split(String::is_empty)
        .map(parse_region)
        .collect()
}

// fn print_regions(regions: &[Region]) {
//     for region in regions {
//         for line in region {
//             for &cell in line {
//                 print!("{}", cell as char);
//             }
//             println!();
//         }
//         println!();
//     }
// }

fn path_bfs(region: &Region, start: (usize, usize)) -> usize {
    let (rows, cols) = (region.len(), region[0].len());

    let mut queue = VecDeque::from([start]);
    let mut visited = Vec::with_capacity(rows * cols);

    for line in region {
        for &cell in line {
            visited.push(cell == b'#');
        }
    }

    let (srow, scol) = start;
    visited[srow * cols + scol] = true;

    for depth in 0.. {
        for _ in 0..queue.len() {
            let (row, col) = queue.pop_front().unwrap();

            if region[row][col] == b'S' {
                return depth;
            }

            for (nrow, ncol) in [(row + 1, col), (row, col + 1), (row - 1, col), (row, col - 1)] {
                let idx = nrow * cols + ncol; 

                if !visited[idx] {
                    visited[idx] = true;
                    queue.push_back((nrow, ncol));
                }
            }
        }
    }

    unreachable!()
}

fn min_instructions_simple(region: &Region) -> usize {
    let mut total: usize = 0;

    for (row, line) in region.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            if cell == b'@' {
                total += path_bfs(region, (row, col));
            }
        }
    }

    total
}

fn min_instructions_broadcast(region: &Region) -> usize {
    let (rows, cols) = (region.len(), region[0].len());

    let state_hash = |state: &[(usize, usize)]| -> usize {
        let mut hash = 0;
        for (row, col) in state {
            hash = (hash * rows + row) * cols + col;
        }
        hash
    };

    let get_next_state = |state: &[(usize, usize)], dr: usize, dc: usize| -> Vec<(usize, usize)> {
        let mut next_state = Vec::with_capacity(state.len());

        for &(r, c) in state {
            let (mut nr, mut nc) = (r + dr, c + dc);
            if region[nr][nc] == b'#' {
                (nr, nc) = (r, c);
            }
            next_state.push((nr, nc));
        }

        next_state
    };

    let mut start = vec![];
    let mut target = vec![];

    for (row, line) in region.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            if cell == b'@' {
                start.push((row, col));
            }
            if cell == b'S' {
                target.push((row, col));
            }
        }
    }

    let get_h_score = |state: &[(usize, usize)]| -> usize {
        state.iter().zip(target.iter())
            .map(|(&(r, c), &(tr, tc))| tr.abs_diff(r) + tc.abs_diff(c))
            .max().unwrap()
    };

    let start_hash = state_hash(&start);
    let target_hash = state_hash(&target);
    let mut costs = HashMap::from([(start_hash, 0)]);
    let mut queue = BinaryHeap::from([(usize::MAX - get_h_score(&start), 0, start, start_hash)]);

    while let Some((_, cost, state, hash)) = queue.pop() {
        if hash == target_hash {
            return cost;
        }

        if costs.get(&hash).is_some_and(|&prev_cost| prev_cost < cost) {
            continue;
        }

        for (dr, dc) in [(1, 0), (0, 1), (usize::MAX, 0), (0, usize::MAX)] {  // usize::MAX works like -1 due to overflow
            let next_state = get_next_state(&state, dr, dc);
            let next_hash = state_hash(&next_state);

            let next_cost = cost + 1;
            if costs.get(&next_hash).is_none_or(|&prev_cost| prev_cost > next_cost) {
                costs.insert(next_hash, next_cost);

                let estimated = next_cost + get_h_score(&state);
                queue.push((usize::MAX - estimated, next_cost, next_state, next_hash));
            }
        }
    }

    panic!("Target unreachable");
}

fn min_instructions_product(regions: &[Region], broadcast: bool) -> usize {
    let min_instructions = if broadcast {
        min_instructions_broadcast
    } else {
        min_instructions_simple
    };

    regions.iter().map(min_instructions).product()
}

fn main() {
    let regions = read_regions();

    let result1 = min_instructions_product(&regions, false);
    println!("Result 1: {result1}");

    let result2 = min_instructions_product(&regions, true);
    println!("Result 2: {result2}");
}
