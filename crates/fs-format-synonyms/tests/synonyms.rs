//! The catalog of synonyms: what resolves, what never does, and every refusal at load.

use fs_format_synonyms::{MAX_TEXT, SynonymProblem, Synonyms};
use fs_core_value::CheckedName;

const DATA: &str = include_str!("../data/command-words.toml");

fn standard() -> Synonyms {
    Synonyms::standard().expect("the shipped catalog loads")
}

fn resolved(name: &str) -> Option<String> {
    standard()
        .canonical(name)
        .map(|word| word.as_str().to_owned())
}

fn refused(text: &str) -> SynonymProblem {
    let problem = Synonyms::from_toml(text).expect_err(text);
    let shown = problem.to_string();
    assert!(
        !shown.chars().any(char::is_control),
        "raw control character in: {shown:?}"
    );
    problem
}

#[test]
fn the_shipped_catalog_loads() {
    assert!(Synonyms::standard().is_ok());
}

#[test]
fn standard_names_fold_case_and_resolve() {
    assert_eq!(resolved("createDocument").as_deref(), Some("create"));
    assert_eq!(resolved("CREATEITEM").as_deref(), Some("create"));
    assert_eq!(resolved("getObject").as_deref(), Some("get"));
    assert_eq!(resolved("getChildren").as_deref(), Some("list"));
    assert_eq!(resolved("getContentChanges").as_deref(), Some("changes"));
    assert_eq!(resolved("moveObject").as_deref(), Some("move"));
}

#[test]
fn a_canonical_word_resolves_to_itself_in_any_case() {
    for word in [
        "create", "get", "update", "delete", "move", "copy", "list", "query", "changes",
    ] {
        assert_eq!(resolved(word).as_deref(), Some(word));
        assert_eq!(resolved(&word.to_uppercase()).as_deref(), Some(word));
    }
    assert_eq!(resolved("COPY").as_deref(), Some("copy"));
    assert_eq!(resolved("MOVE").as_deref(), Some("move"));
    assert_eq!(resolved("Query").as_deref(), Some("query"));
}

#[test]
fn http_verbs_are_no_synonyms_get_and_delete_match_only_as_our_own_words() {
    assert_eq!(resolved("GET").as_deref(), Some("get"));
    assert_eq!(resolved("DELETE").as_deref(), Some("delete"));
    assert_eq!(resolved("POST"), None);
    assert_eq!(resolved("PATCH"), None);
    assert!(
        !DATA.to_lowercase().contains("\"post\"") && !DATA.to_lowercase().contains("\"patch\"")
    );
}

#[test]
fn an_unknown_word_is_not_guessed() {
    assert_eq!(resolved("frobnicate"), None);
    assert_eq!(resolved("lock"), None);
    assert_eq!(resolved("checkOut"), None);
    assert_eq!(resolved(""), None);
    assert_eq!(resolved("créate"), None);
}

#[test]
fn every_synonym_of_the_shipped_data_resolves_to_exactly_one_canonical_word() {
    let root: toml::Table = DATA.parse().expect("data is TOML");
    let words = root["word"].as_table().expect("word table");
    let catalog = standard();
    let mut seen = std::collections::HashSet::new();
    for (canonical, list) in words {
        for synonym in list.as_array().expect("list") {
            let synonym = synonym.as_str().expect("text");
            assert!(seen.insert(synonym.to_owned()), "{synonym} listed twice");
            assert_eq!(
                catalog
                    .canonical(synonym)
                    .map(|w| w.as_str().to_owned())
                    .as_deref(),
                Some(canonical.as_str())
            );
            assert!(!words.contains_key(synonym));
        }
    }
    assert!(!seen.is_empty());
}

#[test]
fn a_stored_word_that_is_no_command_word_is_refused() {
    assert!(matches!(
        refused("[word]\n\"bad word\" = []\n"),
        SynonymProblem::NotAWord(_)
    ));
    assert!(matches!(
        refused("[word]\ncreate = [\"has.dot\"]\n"),
        SynonymProblem::NotAWord(_)
    ));
    assert!(matches!(
        refused("[word]\ncreate = [\"\"]\n"),
        SynonymProblem::NotAWord(_)
    ));
    assert!(matches!(
        refused("[word]\n\"a\\u0007b\" = []\n"),
        SynonymProblem::NotAWord(_)
    ));
}

#[test]
fn a_stored_word_with_an_upper_case_letter_is_refused() {
    assert!(matches!(
        refused("[word]\nCreate = []\n"),
        SynonymProblem::NotLowerCase(_)
    ));
    assert!(matches!(
        refused("[word]\ncreate = [\"createItem\"]\n"),
        SynonymProblem::NotLowerCase(_)
    ));
}

#[test]
fn a_synonym_equal_to_a_canonical_word_is_refused() {
    assert!(matches!(
        refused("[word]\ncreate = [\"get\"]\nget = []\n"),
        SynonymProblem::SynonymIsCanonical(_)
    ));
}

#[test]
fn a_synonym_listed_twice_is_refused() {
    let two = refused("[word]\ncreate = [\"make\"]\nupdate = [\"make\"]\n");
    assert!(matches!(two, SynonymProblem::SynonymTwice(..)));
    let one = refused("[word]\ncreate = [\"make\", \"make\"]\n");
    assert!(matches!(one, SynonymProblem::SynonymTwice(..)));
}

#[test]
fn a_canonical_word_listed_twice_is_refused() {
    assert!(matches!(
        refused("[word]\ncreate = []\ncreate = []\n"),
        SynonymProblem::Syntax(_)
    ));
}

#[test]
fn an_empty_synonym_list_is_fine() {
    let catalog = Synonyms::from_toml("[word]\ncopy = []\n").expect("loads");
    assert_eq!(
        catalog
            .canonical("COPY")
            .map(|w| w.as_str().to_owned())
            .as_deref(),
        Some("copy")
    );
}

#[test]
fn a_file_over_sixteen_kibibytes_is_refused() {
    let padding = "#".repeat(MAX_TEXT);
    let text = format!("{padding}\n[word]\ncopy = []\n");
    assert!(matches!(refused(&text), SynonymProblem::TooLarge(_)));
}

#[test]
fn unknown_tables_keys_and_value_shapes_are_refused() {
    assert!(matches!(
        refused("[word]\ncopy = []\n[other]\nx = 1\n"),
        SynonymProblem::Shape(_)
    ));
    assert!(matches!(
        refused("extra = 1\n[word]\ncopy = []\n"),
        SynonymProblem::Shape(_)
    ));
    assert!(matches!(refused(""), SynonymProblem::Shape(_)));
    assert!(matches!(refused("word = 1\n"), SynonymProblem::Shape(_)));
    assert!(matches!(
        refused("[word]\ncopy = \"x\"\n"),
        SynonymProblem::Shape(_)
    ));
    assert!(matches!(
        refused("[word]\ncopy = [1]\n"),
        SynonymProblem::Shape(_)
    ));
    assert!(matches!(
        refused("[word.copy]\nx = 1\n"),
        SynonymProblem::Shape(_)
    ));
    assert!(matches!(refused("[word\n"), SynonymProblem::Syntax(_)));
}

#[test]
fn attacker_bytes_never_reach_the_display_raw() {
    let shown = refused("[word]\ncreate = [\"a\\nb\\u001b[31m\\u202e\"]\n").to_string();
    assert!(shown.contains("\\n") && shown.contains("\\u{1B}"));
    refused("[word]\n\"x\\ty\\r\" = []\n");
    refused("[word]\n\"\\u001b\" = [\"\\u202e\"]\nfoo = [\"\\u001b\", \"\\u001b\"]\n");
    refused("[word\u{1b}\n");
}

#[test]
fn a_name_longer_than_a_command_word_is_none() {
    assert_eq!(resolved(&"a".repeat(10_000)), None);
    assert_eq!(resolved(&"a".repeat(fs_core_value::COMMAND_WORD_MAX)), None);
    assert_eq!(
        resolved(&"a".repeat(fs_core_value::COMMAND_WORD_MAX + 1)),
        None
    );
}

#[test]
fn a_word_table_without_keys_is_refused_like_an_empty_file() {
    assert!(matches!(refused("[word]\n"), SynonymProblem::Shape(_)));
}
