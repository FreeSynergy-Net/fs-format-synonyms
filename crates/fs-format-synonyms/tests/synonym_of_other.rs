//! `is_synonym_of_other`: true only for a synonym key of the catalog, not for a canonical word.

use fs_format_synonyms::Synonyms;

#[test]
fn only_a_synonym_is_a_synonym_of_another_word() {
    let catalog = Synonyms::standard().expect("the shipped catalog loads");
    for word in ["getobject", "GetObject", "createitem", "deleteobject"] {
        assert!(catalog.is_synonym_of_other(word), "{word}");
    }
    for word in [
        "create",
        "Update",
        "get",
        "delete",
        "mine",
        "",
        "getobject-and-more",
    ] {
        assert!(!catalog.is_synonym_of_other(word), "{word}");
    }
    assert!(!catalog.is_synonym_of_other(&"x".repeat(1000)));
}
