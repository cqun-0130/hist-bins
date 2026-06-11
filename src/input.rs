//! Line-oriented integer reader built on `BufRead`.

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

/// Reads integers from a file, one per line.
pub fn read_numbers(path: &Path) -> io::Result<Vec<i64>> {
    let file = File::open(path)?;
    read_numbers_from(BufReader::new(file))
}

/// Reads integers from any buffered reader, skipping blanks and `#` comments.
pub fn read_numbers_from<R: BufRead>(mut reader: R) -> io::Result<Vec<i64>> {
    let mut values = Vec::new();
    let mut line_no = 0;
    let mut buf = String::new();
    loop {
        buf.clear();
        let read = reader.read_line(&mut buf)?;
        if read == 0 {
            break;
        }
        line_no += 1;
        let trimmed = buf.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        match trimmed.parse::<i64>() {
            Ok(value) => values.push(value),
            Err(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("line {}: expected an integer, got {:?}", line_no, trimmed),
                ))
            }
        }
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn skips_blanks_and_comments() {
        let input = Cursor::new("1\n\n# note\n2\n  \n3\n");
        let values = read_numbers_from(input).unwrap();
        assert_eq!(values, vec![1, 2, 3]);
    }

    #[test]
    fn rejects_garbage_with_line_number() {
        let input = Cursor::new("1\nnope\n");
        let err = read_numbers_from(input).unwrap_err();
        assert!(err.to_string().contains("line 2"));
    }

    #[test]
    fn empty_input_is_empty() {
        let values = read_numbers_from(Cursor::new("")).unwrap();
        assert!(values.is_empty());
    }
}
