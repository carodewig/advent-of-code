//! Perilous Pier

use common::read_input_as_string;
use itertools::Itertools;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Debug)]
enum ColorParseError {
    Invalid,
    Unknown,
}

impl TryFrom<char> for Color {
    type Error = ColorParseError;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            '?' => Err(ColorParseError::Unknown),
            _ => Err(ColorParseError::Invalid),
        }
    }
}

type Barcode = Vec<Option<Color>>;

fn parse_barcodes(input: &str) -> Vec<Barcode> {
    let mut barcodes = vec![];
    for line in input.trim().split('\n') {
        let barcode = line
            .trim()
            .chars()
            .map(|c| Color::try_from(c).ok())
            .collect();
        barcodes.push(barcode);
    }

    barcodes
}

fn matches_sequence_length(barcode: &Barcode, sequence_length: usize) -> bool {
    for start_index in 0..sequence_length {
        let barcode_elems = barcode.iter().skip(start_index).step_by(sequence_length);
        if !barcode_elems.filter_map(|c| *c).all_equal() {
            return false;
        }
    }

    true
}

fn minimum_instruction_sequence(barcode: &Barcode) -> usize {
    let unique_colors: Vec<_> = barcode.iter().filter(|c| c.is_some()).unique().collect();
    if unique_colors.len() <= 1 {
        return 1;
    }

    for instruction_sequence_length in unique_colors.len()..barcode.len() {
        if matches_sequence_length(barcode, instruction_sequence_length) {
            return instruction_sequence_length;
        }
    }

    barcode.len()
}

fn total_instructions(barcodes: &[Barcode]) -> usize {
    barcodes.iter().map(minimum_instruction_sequence).sum()
}

fn main() {
    let barcodes = parse_barcodes(&read_input_as_string(2026, 4).unwrap());
    println!("part 1: {}", total_instructions(&barcodes));

    let barcode = barcodes.into_iter().flatten().collect();
    println!("part 2: {}", total_instructions(&[barcode]));
}

#[cfg(test)]
mod tests {
    use super::{parse_barcodes, total_instructions};

    const SAMPLE1: &'static str = "\
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    ";

    const SAMPLE2: &'static str =
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    #[test]
    fn test_part1() {
        assert_eq!(total_instructions(&parse_barcodes(SAMPLE1)), 16);
    }

    #[test]
    fn test_part2() {
        let barcode = parse_barcodes(SAMPLE2).into_iter().flatten().collect();
        assert_eq!(total_instructions(&[barcode]), 16);
    }
}
