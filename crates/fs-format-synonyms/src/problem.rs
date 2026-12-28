//! Why a catalog of synonyms is refused.
//!
//! Pattern: Value Object - a closed set of causes; attacker bytes are escaped on one line when shown.

use fs_core_format::one_line;

/// Why a catalog is refused. Every text it holds is untrusted; `Display` escapes it with `one_line`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SynonymProblem {
    /// The catalog is longer than the limit (bytes found).
    TooLarge(usize),
    /// The text is not TOML (the reader's message, a duplicate canonical word included).
    Syntax(String),
    /// A table, key or value has an unexpected shape (its place).
    Shape(String),
    /// A stored word is not a valid command word.
    NotAWord(String),
    /// A stored word has an upper-case letter.
    NotLowerCase(String),
    /// A synonym equals a canonical word of the catalog.
    SynonymIsCanonical(String),
    /// A synonym is listed twice, under one canonical word or under two (the synonym, then the two owners).
    SynonymTwice(String, String, String),
}

impl std::fmt::Display for SynonymProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge(bytes) => write!(f, "synonym catalog too large: {bytes} bytes"),
            Self::Syntax(text) => {
                write!(f, "synonym catalog is not valid TOML: {}", one_line(text))
            }
            Self::Shape(place) => write!(
                f,
                "synonym catalog has the wrong shape at {}",
                one_line(place)
            ),
            Self::NotAWord(word) => write!(f, "not a command word: {}", one_line(word)),
            Self::NotLowerCase(word) => {
                write!(f, "stored word is not lower-case: {}", one_line(word))
            }
            Self::SynonymIsCanonical(word) => {
                write!(f, "synonym equals a canonical word: {}", one_line(word))
            }
            Self::SynonymTwice(word, first, second) => write!(
                f,
                "synonym {} is listed under {} and under {}",
                one_line(word),
                one_line(first),
                one_line(second)
            ),
        }
    }
}

impl std::error::Error for SynonymProblem {}
