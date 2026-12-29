//! The standard names of our command words: the catalog of synonyms and its checked reader.
//!
//! The catalog is one TOML file (`data/command-words.toml`): our canonical command word, then the standard names (CMIS,
//! `WebDAV`) that mean the same, all stored lower-case. The reader folds the ASCII case of the asked name and gives back
//! the canonical [`CommandWord`], or nothing: an unknown name is never guessed. HTTP, `OData` and SCIM verbs are never
//! synonyms; `get` and `delete` resolve only because they equal our own words after case folding.
//!
//! Our `delete` is a reversible trash (a restore exists), while the CMIS `deleteObject` it is a synonym of is final: a CMIS
//! delete becomes a reversible trash here, and the synonym stays.
//!
//! The canonical words stay declared by the module sheets; this crate only names the standards' spellings of them.
//!
//! Pattern: Registry - a closed lookup table loaded once, checked at load (fails closed); Value Object - the answer is a
//! checked `CommandWord`.

mod problem;
mod read;
mod word;

pub use problem::SynonymProblem;
pub use read::{MAX_TEXT, Synonyms};
pub use word::command_word;
