use std::{io::{self, BufRead}};
use std::collections::VecDeque;

#[derive(Debug)]
struct ParseManualError;

fn read_manual() -> Result<Vec<Vec<usize>>, ParseManualError> {
    fn line_to_list(line_res: Result<String, io::Error>) -> Result<Vec<usize>, ParseManualError> {
        let line = line_res.map_err(|_| ParseManualError)?;

        let (node_str, adjs_str) = line.split_once('-')
            .ok_or_else(|| ParseManualError)?;

        let node = node_str.parse().map_err(|_| ParseManualError)?;
        let mut list = vec![node];

        for adj_str in adjs_str.split(',') {
            let adj = adj_str.parse().map_err(|_| ParseManualError)?;
            list.push(adj);
        }

        Ok(list)
    }

    let stdin = io::stdin();
    let lists: Vec<Vec<usize>> = stdin.lock().lines()
        .map(line_to_list)
        .collect::<Result<_, _>>()?;

    let max_id = *lists.iter()
        .map(|list| list.iter().max().unwrap_or(&0))
        .max().unwrap_or(&0);

    let mut manual = vec![Vec::with_capacity(4); max_id + 1];
    for list in lists {
        let (node, adjs) = (list[0], &list[1..]);

        manual[node].extend(adjs.iter());

        for &adj in adjs {
            manual[adj].push(node);
        }
    }

    Ok(manual)
}

fn grid_center(manual: &[Vec<usize>]) -> usize {
    let mut queue: VecDeque<usize> = manual.iter().enumerate()
        .filter(|(_, adjs)| adjs.len() == 2)
        .map(|(node, _)| node)
        .collect();
        
    let mut visited: Vec<bool> = manual.iter()
        .map(|adjs| adjs.len() == 2)
        .collect();

    while queue.len() > 1 {
        for _ in 0..queue.len() {
            let node = queue.pop_front().unwrap();

            for &adj in &manual[node] {
                if !visited[adj] {
                    visited[adj] = true;
                    queue.push_back(adj);
                }
            }
        }
    }

    queue[0]
}

fn distance_to(manual: &[Vec<usize>], orig: usize, dest: usize) -> usize {
    let mut queue = VecDeque::from([orig]);
    
    let mut visited = vec![false; manual.len()];
    visited[orig] = true;

    let mut dist = 0;

    loop {
        for _ in 0..queue.len() {
            let node = queue.pop_front().unwrap();
            
            if node == dest {
                return dist;
            }

            for &adj in &manual[node] {
                if !visited[adj] {
                    visited[adj] = true;
                    queue.push_back(adj);
                }
            }
        }

        dist += 1;
    }
}

fn triangulate(x1: i32, y1: i32, x2: i32, y2: i32, x3: i32, y3: i32, d1: i32, d2: i32, d3: i32) -> (i32, i32) {
    const NIL: (i32, i32) = (-1, -1);

    let mut res = NIL;
    
    for x in x1 - d1..x1 + d1 {
        let y = y1 + d1 - (x - x1).abs();

        if (x - x2).abs() + (y - y2).abs() == d2 && (x - x3).abs() + (y - y3).abs() == d3 {
            res = if res == NIL { (x, y) } else { panic!("Multiple solutions found") };
        }
    }

    for x in x1 - d1 + 1..=x1 + d1 {
        let y = y1 - d1 + (x - x1).abs();

        if (x - x2).abs() + (y - y2).abs() == d2 && (x - x3).abs() + (y - y3).abs() == d3 {
            res = if res == NIL { (x, y) } else { panic!("Multiple solutions found") };
        }
    }

    res
}

fn coords_of_2026(manual: &[Vec<usize>]) -> (i32, i32) {
    const X1: i32 = 47;
    const Y1: i32 = 30;
    const X2: i32 = 29;
    const Y2: i32 = 59;
    const X3: i32 = 56;
    const Y3: i32 = 35;

    // At least for my input, using triangulation with the first three points gives multiple solutions
    // lying on the same line, so I get the coordinates of the fourth point and use it for the
    // triangulation we need

    let d14 = distance_to(manual, 1, 4) as i32;
    let d24 = distance_to(manual, 2, 4) as i32;
    let d34 = distance_to(manual, 3, 4) as i32;

    let (x4, y4) = triangulate(X1, Y1, X2, Y2, X3, Y3, d14, d24, d34);

    let dist1 = distance_to(manual, 1, 2026) as i32;
    let dist2 = distance_to(manual, 2, 2026) as i32;
    let dist4 = distance_to(manual, 4, 2026) as i32;

    triangulate(X1, Y1, X2, Y2, x4, y4, dist1, dist2, dist4)
}

fn main() {
    let manual = read_manual().expect("Could not read manual from input");

    let result1 = grid_center(&manual);
    println!("Answer 1: {result1}");

    let result2 = coords_of_2026(&manual);
    println!("Answer 2: {result2:?}");
}
