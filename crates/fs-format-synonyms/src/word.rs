//! The one reading of a word of a command text: a standard's name or our own command word.
//!
//! Pattern: Facade - the closed shipped catalog is loaded once; a name in it (`createItem`, any case) gives the canonical word
//! (`create`), so every surface that reads a word (target text, workflow step, MCP call) gives the same word bytes. A word
//! that is not in the catalog is the module's own word and must be a command word as written (lower-case kebab); it is never
//! guessed. A module word that equals a catalog synonym would be shadowed by it, so the sheet reader refuses such a word.

use std::sync::OnceLock;

use fs_core_value::{CheckedName, CommandWord};

use crate::Synonyms;

/// The shipped catalog, read once; `None` only if the shipped file were refused (a test fails first).
fn catalog() -> Option<&'static Synonyms> {
    static CATALOG: OnceLock<Option<Synonyms>> = OnceLock::new();
    CATALOG.get_or_init(|| Synonyms::standard().ok()).as_ref()
}

/// The command word `text` stands for, or `None` when it is neither a catalog name nor a command word.
#[must_use]
pub fn command_word(text: &str) -> Option<CommandWord> {
    catalog()
        .and_then(|catalog| catalog.canonical(text))
        .or_else(|| CommandWord::parse(text).ok())
}

#[cfg(test)]
mod tests {
    use super::catalog;

    #[test]
    fn the_shipped_catalog_loads() {
        assert!(catalog().is_some());
    }
}
