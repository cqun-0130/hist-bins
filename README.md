# hist-bins

Small CLI that turns a file of integers into a fixed-width text histogram.
Std only, one binary, no config files.

## Why

Quick look at distributions while eyeballing eval runs. A column of numbers
tells you nothing; a histogram shows where the pile sits.

## Behaviour

- Reads one integer per line; blank lines and `#` comments are skipped.
- `--bins` sets bucket count (default 10), `--width` sets bar width (default 40).
- Range comes from the input; a flat input still gets usable buckets.
- The top edge of the last bucket is inclusive, so the max value lands inside.
- A non-integer line aborts with its line number and exit code 1.

## Usage

```
cargo run --quiet -- nums.txt --bins 10
```

```
bins: 10  width: 2.00  samples: 6
[     0.00,      2.00)       2 ##
[     2.00,      4.00)       1 #
[     4.00,      6.00)       3 ###
```

## Caveats

- Everything is loaded into memory; fine for logs, not for huge dumps.
- Samples are parsed as i64 and binned as f64, so extremes lose precision.
- Plain text on stdout, errors on stderr.

## Tests

```
cargo test
```
