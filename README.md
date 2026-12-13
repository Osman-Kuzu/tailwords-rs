# tailwords-rs
Print the last up-to-three whitespace-separated words from every line of a local UTF-8 text file.
## What it does
The program reads one local UTF-8 file and prints the last three words from each line, using `split_whitespace` semantics and joining selected words with single spaces. Blank or whitespace-only lines produce empty output lines, a final line without a trailing newline is processed, and an empty file prints nothing. It exits with 0 on success, 2 for the wrong number of arguments, and 1 when the file is missing, unreadable, or not valid UTF-8.
## Quick start
```
cargo run --quiet -- sample.txt
```
```
beta gamma delta

one two
has four words
```
The output keeps the final up-to-three words from each input line; the blank line remains an empty output line. The program reads only the file path supplied on the command line.
## Tests
```
cargo test -j 1
```
Rust standard library only.
## Roadmap
Further work is tracked in [ROADMAP.md](ROADMAP.md), including optional streaming for very large files.
