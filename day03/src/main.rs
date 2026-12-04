use utils::read_lines;

fn count_squares(map: &[Vec<u8>]) -> usize {
    let (rows, cols) = (map.len(), map[0].len());
    let mut count = 0;
    let mut nzcols = Vec::with_capacity(cols);

    for row in 0..rows {
        for col in 0..cols {
            if map[row][col] == b'#' {
                nzcols.push(col);
            }
        }
        
        for i in 0..nzcols.len() {
            let col1 = nzcols[i];
            for j in i + 1..nzcols.len() {
                let col2 = nzcols[j];
                let row2 = row + (col2 - col1);

                if row2 < rows && map[row2][col1] == b'#' && map[row2][col2] == b'#' {
                    count += 1;
                }
            }
        }

        nzcols.clear();
    }

    count
}

fn count_rotated_squares(map: &[Vec<u8>]) -> usize {
    let (rows, cols) = (map.len(), map[0].len());

    let mut count = 0;

    for r in 0..rows {
        for c in 0..cols {
            if map[r][c] != b'#' {
                continue;
            }

            for dr in 0..=(rows - 1 - r).min(c) {
                for dc in 1..(cols - c).min(rows - r - dr) {
                    count += (map[r + dr][c + dc] == b'#'
                        && map[r + dc][c - dr] == b'#'
                        && map[r + dr + dc][c + dc - dr] == b'#') as usize;
                }
            }
        }
    }

    count
}

fn main() {
    let map = read_lines();

    let result1 = count_squares(&map);
    println!("Answer 1: {result1}");

    let result2 = count_rotated_squares(&map);
    println!("Answer 2: {result2}");
}
