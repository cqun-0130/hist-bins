//! Command line entry point for the histogram builder.

mod histogram;
mod input;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use histogram::Histogram;

const USAGE: &str = "usage: hist <file> [--bins N] [--width N]";

struct Options {
    path: PathBuf,
    bins: usize,
    width: usize,
}

fn parse_args<I: Iterator<Item = String>>(args: I) -> Result<Options, String> {
    let mut args = args;
    let mut path: Option<PathBuf> = None;
    let mut bins = 10usize;
    let mut width = 40usize;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Err(String::from("help requested")),
            "--bins" => {
                let raw = args.next().ok_or("--bins needs a value")?;
                bins = raw.parse().map_err(|_| "--bins must be a positive integer")?;
            }
            "--width" => {
                let raw = args.next().ok_or("--width needs a value")?;
                width = raw.parse().map_err(|_| "--width must be a positive integer")?;
            }
            flag if flag.starts_with('-') => return Err(format!("unknown flag: {}", flag)),
            value => {
                if path.is_some() {
                    return Err(String::from("only one input file is accepted"));
                }
                path = Some(PathBuf::from(value));
            }
        }
    }
    let path = path.ok_or("missing input file")?;
    if bins == 0 {
        return Err(String::from("--bins must be at least 1"));
    }
    if width == 0 {
        return Err(String::from("--width must be at least 1"));
    }
    Ok(Options { path, bins, width })
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_args(args.into_iter()) {
        Ok(opts) => opts,
        Err(message) => {
            if message != "help requested" {
                eprintln!("hist: {}", message);
            }
            eprintln!("{}", USAGE);
            return ExitCode::from(2);
        }
    };
    let values = match input::read_numbers(&opts.path) {
        Ok(values) => values,
        Err(err) => {
            eprintln!("hist: {}: {}", opts.path.display(), err);
            return ExitCode::FAILURE;
        }
    };
    if values.is_empty() {
        eprintln!("hist: no numbers in {}", opts.path.display());
        return ExitCode::FAILURE;
    }
    let hist = match Histogram::from_values(&values, opts.bins) {
        Some(hist) => hist,
        None => {
            eprintln!("hist: could not build a histogram from the input");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "bins: {}  width: {:.2}  samples: {}",
        opts.bins,
        hist.bin_width(),
        hist.total()
    );
    print!("{}", hist.render(opts.width));
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(args: &[&str]) -> Result<Options, String> {
        parse_args(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn defaults_apply() {
        let parsed = opts(&["nums.txt"]).unwrap();
        assert_eq!(parsed.bins, 10);
        assert_eq!(parsed.width, 40);
    }

    #[test]
    fn flags_override_defaults() {
        let parsed = opts(&["nums.txt", "--bins", "4", "--width", "12"]).unwrap();
        assert_eq!(parsed.bins, 4);
        assert_eq!(parsed.width, 12);
    }

    #[test]
    fn missing_file_is_an_error() {
        assert!(opts(&["--bins", "3"]).is_err());
    }

    #[test]
    fn zero_bins_is_an_error() {
        assert!(opts(&["nums.txt", "--bins", "0"]).is_err());
    }
}
