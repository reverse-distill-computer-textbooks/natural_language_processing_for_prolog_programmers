//! A deterministic position-threaded grammar for two-token sentences.
#[derive(Clone, Copy, PartialEq)]
enum Number { One, Many }

fn word(tokens: &[&str], start: usize, lexicon: &[(&str, Number)]) -> Option<(Number, usize)> {
    let token = tokens.get(start)?;
    lexicon.iter().find(|(key, _)| key == token).map(|(_, n)| (*n, start + 1))
}

fn sentence(tokens: &[&str], start: usize) -> Option<usize> {
    use Number::{Many, One};
    let (noun, middle) = word(tokens, start, &[("tile", One), ("tiles", Many)])?;
    let (verb, end) = word(tokens, middle, &[("shifts", One), ("shift", Many)])?;
    (noun == verb).then_some(end)
}

fn accepts(tokens: &[&str]) -> bool {
    sentence(tokens, 0) == Some(tokens.len())
}

fn main() {
    if std::env::args().any(|arg| arg == "--test") {
        let alphabet = ["tile", "tiles", "shift", "shifts", "?"];
        let mut cases = 0;
        for n in 0..=4u32 {
            for mut i in 0..5usize.pow(n) {
                let mut tokens = Vec::new();
                for _ in 0..n {
                    tokens.push(alphabet[i % 5]);
                    i /= 5;
                }
                assert_eq!(accepts(&tokens), matches!(tokens.as_slice(), ["tile", "shifts"] | ["tiles", "shift"]));
                cases += 1;
            }
        }
        assert_eq!(sentence(&["?", "tile", "shifts", "?"], 1), Some(3));
        println!("passed {cases} oracle cases and offset check");
    } else {
        for line in ["tile shifts", "tiles shift", "tile shift", "tiles shift ?"] {
            let tokens: Vec<_> = line.split_whitespace().collect();
            println!("{line}: {}", u8::from(accepts(&tokens)));
        }
    }
}
