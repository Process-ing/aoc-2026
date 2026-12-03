use std::io::{self, BufRead, Read};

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

pub fn read_string() -> String {
  let stdin = io::stdin();
  let mut buf = String::new();
  
  stdin.lock().read_to_string(&mut buf).unwrap();
  buf.trim().to_string()
}

pub fn read_grid<'a>() -> Vec<Vec<u8>> {
  let stdin = io::stdin();
  
  stdin.lock().lines()
    .map(|s| s.unwrap().as_bytes().to_vec())
    .collect()
}