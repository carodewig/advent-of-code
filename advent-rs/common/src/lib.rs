mod fetch_input;
mod location;
mod read_file;

pub use fetch_input::{delete_input_file, fetch_input_file};
pub use location::{Location, Step};
use read_file::{read_file_as_lines, read_file_as_string};

/// Read input file and return it as a string.
///
/// Downloads the file if it does not exist locally.
///
/// # Panics
/// Will panic if the download is not successful.
#[must_use]
pub fn read_input_as_string(year: u16, day: u8) -> Option<String> {
    read_file_as_string(fetch_input_file(year, day).unwrap())
}

/// Read input file and return it as a Vec<String>, one line per element.
///
/// Downloads the file if it does not exist locally.
///
/// # Panics
/// Will panic if the download is not successful.
#[must_use]
pub fn read_input_as_lines(year: u16, day: u8) -> Option<Vec<String>> {
    read_file_as_lines(fetch_input_file(year, day).unwrap())
}
