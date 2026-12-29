//! The catalog of synonyms: loading with every check, and the lookup.
//!
//! Pattern: Registry - names to canonical words; Interpreter - a small TOML document read into one checked table.

use std::collections::HashMap;

use fs_core_value::{COMMAND_WORD_MAX, CheckedName, CommandWord};
use toml::Value;

use crate::SynonymProblem;

/// The largest catalog text, in bytes.
pub const MAX_TEXT: usize = 16 * 1024;

const STANDARD: &str = include_str!("../data/command-words.toml");

/// The synonyms of the command words: every canonical word and every synonym, each to its canonical word.
#[derive(Clone, Debug)]
pub struct Synonyms {
    lookup: HashMap<String, CommandWord>,
}

impl Synonyms {
    /// The shipped catalog.
    ///
    /// # Errors
    /// The shipped file is refused: no half catalog is given.
    pub fn standard() -> Result<Self, SynonymProblem> {
        Self::from_toml(STANDARD)
    }

    /// A catalog read from `text` (shape: a `[word]` table of `canonical = ["synonym", ...]`).
    ///
    /// # Errors
    /// `SynonymProblem`: too large, not TOML, an unknown table, key or value shape, a stored word that is no command
    /// word or not lower-case, a synonym equal to a canonical word, a synonym listed twice, a canonical word twice, a `[word]` table without keys.
    pub fn from_toml(text: &str) -> Result<Self, SynonymProblem> {
        if text.len() > MAX_TEXT {
            return Err(SynonymProblem::TooLarge(text.len()));
        }
        let root: toml::Table = text
            .parse()
            .map_err(|error: toml::de::Error| SynonymProblem::Syntax(error.to_string()))?;
        if root.len() != 1 {
            let other = root
                .keys()
                .find(|key| *key != "word")
                .map_or("word", String::as_str);
            return Err(SynonymProblem::Shape(other.to_owned()));
        }
        let Some(Value::Table(words)) = root.get("word") else {
            return Err(SynonymProblem::Shape("word".to_owned()));
        };
        if words.is_empty() {
            return Err(SynonymProblem::Shape("word".to_owned()));
        }
        let mut lookup = HashMap::new();
        for canonical in words.keys() {
            lookup.insert(canonical.clone(), checked(canonical)?);
        }
        let mut owners: HashMap<&str, &str> = HashMap::new();
        for (canonical, value) in words {
            let Value::Array(list) = value else {
                return Err(SynonymProblem::Shape(format!("word.{canonical}")));
            };
            for item in list {
                let Value::String(synonym) = item else {
                    return Err(SynonymProblem::Shape(format!("word.{canonical}")));
                };
                checked(synonym)?;
                if words.contains_key(synonym) {
                    return Err(SynonymProblem::SynonymIsCanonical(synonym.clone()));
                }
                if let Some(first) = owners.insert(synonym, canonical) {
                    return Err(SynonymProblem::SynonymTwice(
                        synonym.clone(),
                        first.to_owned(),
                        canonical.clone(),
                    ));
                }
                lookup.insert(synonym.clone(), checked(canonical)?);
            }
        }
        Ok(Self { lookup })
    }

    /// The canonical command word of `name` (ASCII case folded, the fold is ASCII-only), when `name` is a canonical word
    /// of the catalog or one of its synonyms; `None` otherwise. An unknown word is not guessed; a name longer than a
    /// command word is `None` before anything is copied. `get` and `delete` resolve because they equal our own words; an
    /// HTTP, `OData` or SCIM verb is never a SYNONYM, it is never entered in the catalog.
    #[must_use]
    pub fn canonical(&self, name: &str) -> Option<CommandWord> {
        if name.len() > COMMAND_WORD_MAX {
            return None;
        }
        self.lookup.get(&name.to_ascii_lowercase()).cloned()
    }

    /// Whether `word` (ASCII case folded) is a synonym of ANOTHER word: a key of the catalog that is not itself a
    /// canonical word. A canonical word (`create`) and a word the catalog does not know give `false`.
    #[must_use]
    pub fn is_synonym_of_other(&self, word: &str) -> bool {
        if word.len() > COMMAND_WORD_MAX {
            return false;
        }
        let folded = word.to_ascii_lowercase();
        self.lookup
            .get(&folded)
            .is_some_and(|canonical| canonical.as_str() != folded)
    }
}

/// `word` as a command word, stored lower-case.
fn checked(word: &str) -> Result<CommandWord, SynonymProblem> {
    if word.bytes().any(|byte| byte.is_ascii_uppercase()) {
        return Err(SynonymProblem::NotLowerCase(word.to_owned()));
    }
    CommandWord::parse(word).map_err(|_| SynonymProblem::NotAWord(word.to_owned()))
}
