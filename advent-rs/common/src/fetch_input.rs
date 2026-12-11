use curl::easy::Easy;
use std::{env::temp_dir, fs::File, io::Write, path::PathBuf};

const COOKIE: &str = "session=INSERT_SESSION_COOKIE_HERE";

fn url(year: u16, day: u8) -> String {
    format!("https://adventofcode.com/{year}/day/{day}/input")
}

fn local_path(year: u16, day: u8) -> PathBuf {
    let mut path = temp_dir();
    path.push(format!("{year}_{day}.txt"));
    path
}

#[derive(Debug)]
pub enum DownloadError {
    #[allow(dead_code)]
    Curl(curl::Error),

    #[allow(dead_code)]
    Io(std::io::Error),

    InvalidCookie,
}

impl From<curl::Error> for DownloadError {
    fn from(error: curl::Error) -> Self {
        Self::Curl(error)
    }
}

impl From<std::io::Error> for DownloadError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

/// Download advent-of-code input file to a local path. Return that
/// path if the download succeeded.
fn download_to_local(year: u16, day: u8) -> Result<PathBuf, DownloadError> {
    let output_file_path = local_path(year, day);
    let mut output_file = File::create(output_file_path.clone())?;

    const INVALID_RESULT: &[u8; 29] = b"Puzzle inputs differ by user.";
    let mut data_buffer = Vec::with_capacity(INVALID_RESULT.len());

    let mut handle = Easy::new();
    handle.url(&url(year, day))?;
    handle.cookie(COOKIE)?;

    let mut transfer = handle.transfer();
    transfer.write_function(|data| {
        let remaining_data_elems = INVALID_RESULT.len().saturating_sub(data_buffer.len());
        data_buffer.extend_from_slice(&data[..remaining_data_elems]);

        output_file.write_all(data).unwrap();
        Ok(data.len())
    })?;
    transfer.perform()?;

    drop(transfer);

    // remove the attempted download if it's invalid
    if data_buffer.starts_with(INVALID_RESULT) {
        delete_input_file(year, day);
        return Err(DownloadError::InvalidCookie);
    }

    Ok(output_file_path)
}

fn fetch_input_file_internal(year: u16, day: u8) -> (Result<PathBuf, DownloadError>, bool) {
    let output_file_path = local_path(year, day);
    if output_file_path.exists() {
        (Ok(output_file_path), false)
    } else {
        (download_to_local(year, day), true)
    }
}

pub fn delete_input_file(year: u16, day: u8) {
    let output_file_path = local_path(year, day);
    if output_file_path.exists() {
        let _ = std::fs::remove_file(&output_file_path);
    }
}

pub fn fetch_input_file(year: u16, day: u8) -> Result<PathBuf, DownloadError> {
    fetch_input_file_internal(year, day).0
}

#[cfg(test)]
mod tests {
    use super::{download_to_local, fetch_input_file_internal};
    use std::fs::remove_file;

    #[test]
    fn successfully_downloads_file() {
        let file = download_to_local(2023, 1);
        assert!(file.is_ok());
        remove_file(file.unwrap()).unwrap();
    }

    #[test]
    fn only_downloads_file_once() {
        let (file, ran_download) = fetch_input_file_internal(2021, 7);
        assert!(file.is_ok());
        assert!(ran_download);

        let (file, ran_download) = fetch_input_file_internal(2021, 7);
        assert!(file.is_ok());
        assert!(!ran_download);

        remove_file(file.unwrap()).unwrap();
    }
}
