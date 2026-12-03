use utils::read_string;

const NUM_COLORS: usize = 6;

#[inline]
fn to_code(color: u8) -> usize {
  match color {
    b'r' => 0,
    b'o' => 1,
    b'y' => 2,
    b'g' => 3,
    b'b' => 4,
    b'v' => 5,
    _ => panic!()
  }
}

fn get_distance(program: &[u8]) -> usize {
  let (mut dist, mut pos) = (0, 0);

  for &color in program {
    let next_pos = to_code(color);
    dist += (next_pos + NUM_COLORS - pos - 1) % NUM_COLORS + 1;
    pos = next_pos;
  }

  dist
}

fn get_max_distance(program: &[u8]) -> usize {
  let mut counts = [0; NUM_COLORS];

  for &color in program {
    let pos = to_code(color);
    counts[pos] += 1;
  }

  let (mut dist, mut last_pos) = (counts[0] * NUM_COLORS, 0);

  for pos in (1..NUM_COLORS).rev() {
    if counts[pos] > 0 {
      dist += (pos + NUM_COLORS - last_pos) % NUM_COLORS + (counts[pos] - 1) * NUM_COLORS;
      last_pos = pos;
    }
  }

  dist
}

fn main() {
  let program = read_string().into_bytes();

  let result1 = get_distance(&program);
  println!("Answer 1: {result1}");

  let result2 = get_max_distance(&program);
  println!("Answer 2: {result2}");
}
