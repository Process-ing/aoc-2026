use utils::read_lines;

fn is_valid_insts(barcode: &[u8], count: usize) -> bool {
    let mut inst_seq: Vec<u8> = barcode[..count].iter().cloned().collect();

    for idx in count..barcode.len() {
        if inst_seq[idx % count] == b'?' {
            inst_seq[idx % count] = barcode[idx];

        } else if barcode[idx] != inst_seq[idx % count] && barcode[idx] != b'?' {
            return false;
        }
    }

    true
}

fn min_inst_count(barcode: &[u8]) -> usize {
    for count in 1..barcode.len() {
        if is_valid_insts(barcode, count) {
            return count;
        }
    }

    barcode.len()
}

fn min_inst_total(barcodes: &[Vec<u8>]) -> usize {
    barcodes.iter()
        .map(|b| min_inst_count(b))
        .sum()
}

fn main() {
    let barcodes: Vec<Vec<u8>> = read_lines();
    let result1 = min_inst_total(&barcodes);
    println!("Answer 1: {result1}");

    let long_barcode = barcodes.concat();
    let result2 = min_inst_count(&long_barcode);
    println!("Answer 2: {result2}");
}
