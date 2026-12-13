use std::env;
use std::fs;
use std::process;

fn last_words(line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    let start = words.len().saturating_sub(3);
    words[start..].join(" ")
}

fn process_text(text: &str) -> Vec<String> {
    text.lines().map(last_words).collect()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <file>", args[0]);
        process::exit(2);
    }

    let text = match fs::read_to_string(&args[1]) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("error: could not read '{}': {}", args[1], error);
            process::exit(1);
        }
    };

    for line in process_text(&text) {
        println!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::{last_words, process_text};

    #[test]
    fn takes_the_last_three_words_from_a_long_line() {
        assert_eq!(last_words("one two three four five"), "three four five");
    }

    #[test]
    fn keeps_exactly_three_words() {
        assert_eq!(last_words("one two three"), "one two three");
    }

    #[test]
    fn keeps_fewer_than_three_words() {
        assert_eq!(last_words("one two"), "one two");
    }

    #[test]
    fn handles_a_single_word() {
        assert_eq!(last_words("one"), "one");
    }

    #[test]
    fn blank_lines_produce_empty_output() {
        assert_eq!(last_words("   \t  "), "");
    }

    #[test]
    fn leading_whitespace_is_ignored() {
        assert_eq!(last_words("  one   two three"), "one two three");
    }

    #[test]
    fn empty_input_has_no_lines() {
        assert!(process_text("").is_empty());
    }

    #[test]
    fn final_line_without_a_newline_is_processed() {
        assert_eq!(
            process_text("one two three four\nlast line"),
            ["two three four", "last line"]
        );
    }
}
