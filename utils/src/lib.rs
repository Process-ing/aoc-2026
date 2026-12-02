use std::io::{self, BufRead};

pub fn read_list() -> Vec<i32> {
  let list_to_num = |line: String| -> i32 {
    line.trim().parse().unwrap()
  };

  let stdin = io::stdin();
  let lines = stdin.lock().lines().map(|s| s.unwrap());
  
  lines.into_iter()
    .map(list_to_num)
    .collect()
}
