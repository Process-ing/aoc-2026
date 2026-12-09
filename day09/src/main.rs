use std::{collections::VecDeque, io::{self, BufRead}};

#[derive(Debug)]
struct ParseMainboardError;

fn read_mainboard() -> Result<Vec<Vec<u8>>, ParseMainboardError> {
    let stdin = io::stdin();
    let lines = stdin.lock().lines()
        .map(|line| line.map_err(|_| ParseMainboardError))
        .collect::<Result<Vec<String>, _>>()?;

    let width = lines.get(0).ok_or_else(|| ParseMainboardError)?.len();

    let valid_cell = |b: &u8| -> bool {
        [b'#', b'.', b'|', b'-', b'F', b'7', b'L', b'J'].contains(b)
    };

    let parse_line = |line: String| -> Result<Vec<u8>, ParseMainboardError> {
        let bytes = line.into_bytes();

        if bytes.len() == width && bytes.iter().all(valid_cell) {
            Ok(bytes)
        } else {
            Err(ParseMainboardError)
        }
    };

    let mainboard = lines.into_iter()
        .map(parse_line)
        .collect::<Result<Vec<Vec<u8>>, _>>()?;

    Ok(mainboard)
}

const CON_UP: u32 = 1 << 0;
const CON_LEFT: u32 = 1 << 1;
const CON_DOWN: u32 = 1 << 2;
const CON_RIGHT: u32 = 1 << 3;
const BLOCK_UP: u32 = 1 << 4;
const BLOCK_LEFT: u32 = 1 << 5;
const BLOCK_DOWN: u32 = 1 << 6;
const BLOCK_RIGHT: u32 = 1 << 7;

fn connection_mask(mainboard: &[Vec<u8>], row: usize, col: usize) -> u32 {
    let (rows, cols) = (mainboard.len(), mainboard[0].len());
    let mut res = 0;

    if row > 0 {
        let adj = mainboard[row - 1][col];
        if [b'|', b'F', b'7'].contains(&adj) {
            res |= CON_UP;
        } else if adj != b'.' {
            res |= BLOCK_UP;
        }
    } else {
        res |= BLOCK_UP;
    }

    if row < rows - 1 {
        let adj = mainboard[row + 1][col];
        if [b'|', b'L', b'J'].contains(&adj) {
            res |= CON_DOWN;
        } else if adj != b'.' {
            res |= BLOCK_DOWN;
        }
    } else {
        res |= BLOCK_DOWN;
    };

    if col > 0 {
        let adj = mainboard[row][col - 1];
        if [b'-', b'F', b'L'].contains(&adj) {
            res |= CON_LEFT;
        } else if adj != b'.' {
            res |= BLOCK_LEFT;
        }
    } else {
        res |= BLOCK_LEFT;
    }

    if col < cols - 1 {
        let adj = mainboard[row][col + 1];
        if [b'-', b'7', b'J'].contains(&adj) {
            res |= CON_RIGHT;
        } else if adj != b'.' {
            res |= BLOCK_RIGHT;
        }
    } else {
        res |= BLOCK_RIGHT;
    };

    res
}

fn repair_circuit_simple(mainboard: &mut [Vec<u8>]) {
    let (rows, cols) = (mainboard.len(), mainboard[0].len());

    let mut queue: VecDeque<(usize, usize)> = (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (row, col)))
        .collect();

    while let Some((row, col)) = queue.pop_front() {
        if row >= rows || col >= cols || mainboard[row][col] != b'.' {
            continue;
        }

        let con_mask = connection_mask(mainboard, row, col);

        let cell_update = if (con_mask & (CON_UP | CON_DOWN)).count_ones() == 2 || (con_mask & (BLOCK_LEFT | BLOCK_RIGHT)).count_ones() == 2 {
            b'|'
        } else if (con_mask & (CON_LEFT | CON_RIGHT)).count_ones() == 2 || (con_mask & (BLOCK_UP | BLOCK_DOWN)).count_ones() == 2 {
            b'-'
        } else if (con_mask & (CON_DOWN | CON_RIGHT)).count_ones() == 2 || (con_mask & (BLOCK_UP | BLOCK_LEFT)).count_ones() == 2 {
            b'F'
        } else if (con_mask & (CON_DOWN | CON_LEFT)).count_ones() == 2 || (con_mask & (BLOCK_UP | BLOCK_RIGHT)).count_ones() == 2 {
            b'7'
        } else if (con_mask & (CON_UP | CON_RIGHT)).count_ones() == 2 || (con_mask & (BLOCK_DOWN | BLOCK_LEFT)).count_ones() == 2 {
            b'L'
        } else if (con_mask & (CON_UP | CON_LEFT)).count_ones() == 2 || (con_mask & (BLOCK_DOWN | BLOCK_RIGHT)).count_ones() == 2 {
            b'J'
        } else {
            b'.'
        };

        if cell_update != b'.' {
            mainboard[row][col] = cell_update;
            queue.extend([(row - 1, col), (row + 1, col), (row, col - 1), (row, col + 1)]);
        }
    }
}

fn repair_circuit_complete(mainboard: &mut [Vec<u8>]) {
    repair_circuit_backtrack(mainboard);
}

fn has_multiple_components(mainboard: &[Vec<u8>]) -> bool {
    let (rows, cols) = (mainboard.len(), mainboard[0].len());
    let mut visited = vec![false; rows * cols];

    let mut prev_component = false;

    for row in 0..rows {
        for col in 0..cols {
            if ![b'.', b'#'].contains(&mainboard[row][col]) && !visited[row * cols + col]
                && component_dfs(mainboard, &mut visited, row, col) {
                if prev_component {
                    return true;
                }
                prev_component = true;
            }
        }
    }

    false
}

fn get_neighbors(cell: u8, row: usize, col: usize) -> [(usize, usize); 2] {
    match cell {
        b'|' => [(row - 1, col), (row + 1, col)],
        b'-' => [(row, col - 1), (row, col + 1)],
        b'F' => [(row + 1, col), (row, col + 1)],
        b'7' => [(row + 1, col), (row, col - 1)],
        b'L' => [(row - 1, col), (row, col + 1)],
        b'J' => [(row - 1, col), (row, col - 1)],
        _ => panic!()
    }
}

fn component_dfs(mainboard: &[Vec<u8>], visited: &mut [bool], row: usize, col: usize) -> bool {
    let cols = mainboard[0].len();
    visited[row * cols + col] = true;

    let mut none_visited = true;
    for (nrow, ncol) in get_neighbors(mainboard[row][col], row, col) {
        if !visited[nrow * cols + ncol] {
            none_visited = false;

            if mainboard[nrow][ncol] != b'.' && component_dfs(mainboard, visited, nrow, ncol) {
                return true;
            }
        }
    }

    none_visited
}

fn get_valid_options(mainboard: &[Vec<u8>], row: usize, col: usize) -> Vec<u8> {
    let con_mask = connection_mask(mainboard, row, col);
    let mut options = vec![];

    if con_mask & (BLOCK_DOWN | BLOCK_RIGHT | CON_UP | CON_LEFT) == 0 {
        options.push(b'F');
    }
    if con_mask & (BLOCK_DOWN | BLOCK_LEFT | CON_UP | CON_RIGHT) == 0 {
        options.push(b'7');
    }
    if con_mask & (BLOCK_UP | BLOCK_RIGHT | CON_DOWN | CON_LEFT) == 0 {
        options.push(b'L');
    }
    if con_mask & (BLOCK_UP | BLOCK_LEFT | CON_DOWN | CON_RIGHT) == 0 {
        options.push(b'J');
    };
    if con_mask & (BLOCK_UP | BLOCK_DOWN | CON_LEFT | CON_RIGHT) == 0 {
        options.push(b'|');
    }
    if con_mask & (BLOCK_LEFT | BLOCK_RIGHT | CON_UP | CON_DOWN) == 0 {
        options.push(b'-');
    }

    options
}

fn repair_circuit_backtrack(mainboard: &mut [Vec<u8>]) -> bool {
    let (rows, cols) = (mainboard.len(), mainboard[0].len());

    let mut next_pos: Option<(usize, usize, Vec<u8>)> = None;

    for row in 0..rows {
        for col in 0..cols {
            if mainboard[row][col] == b'.' {
                let options = get_valid_options(mainboard, row, col);
                if next_pos.as_ref().is_none_or(|(_, _, nopt)| nopt.len() > options.len()) {
                    next_pos = Some((row, col, options));
                }
            }
        }
    }

    let Some((row, col, options)) = next_pos else {
        return true;
    };

    for option in options {
        let clone: Vec<Vec<u8>> = mainboard.iter().cloned().collect();

        mainboard[row][col] = option;
        repair_circuit_simple(mainboard);

        if !has_multiple_components(mainboard) && repair_circuit_backtrack(mainboard) {
            return true;
        }

        for row in 0..rows {
            mainboard[row].copy_from_slice(&clone[row]);
        }
    }

    false
}

fn print_time(mainboard: &[Vec<u8>]) -> usize {
    let mut time = 0;

    for (row, line) in mainboard.into_iter().enumerate() {
        for (col, cell) in line.into_iter().enumerate() {
            let pos_factor = 1 + row + 1000 * col;
            let base = match cell {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0
            };

            time += base * pos_factor;
        }
    } 

    time
}

fn main() {
    let mut mainboard = read_mainboard().expect("Could not read mainboard from input");
    
    repair_circuit_simple(&mut mainboard);

    let result1 = print_time(&mainboard);
    println!("Result 1: {result1}");

    repair_circuit_complete(&mut mainboard);

    let result2 = print_time(&mainboard);
    println!("Result 2: {result2}");
}
