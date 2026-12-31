use std::collections::HashSet;
use tiktoken_rs::{CoreBPE, ENDOFTEXT, Rank, cl100k_base_singleton};

#[test]
fn checked_encoding_preserves_prefixes_and_completions() {
    let bpe = cl100k_base_singleton();
    for text in ["", "hello wor", "世界 🚀", "hello\n\n", ENDOFTEXT] {
        let allowed = HashSet::new();
        let result = bpe.try_encode_unstable(text, &allowed).unwrap();
        #[allow(deprecated)]
        let legacy: (Vec<Rank>, HashSet<Vec<Rank>>) = bpe._encode_unstable_native(text, &allowed);
        assert_eq!(result, legacy);
        let (stable, completions) = result;
        let prefix = bpe.decode_bytes(&stable).unwrap();
        let suffix = text.as_bytes().strip_prefix(prefix.as_slice()).unwrap();
        if suffix.is_empty() {
            assert!(completions.is_empty());
        } else {
            assert!(
                completions
                    .iter()
                    .any(|ids| bpe.decode_bytes(ids).unwrap().starts_with(suffix))
            );
        }
    }
}

#[test]
fn allowed_special_token_ends_the_unstable_suffix() {
    let bpe = cl100k_base_singleton();
    let text = "hello<|endoftext|>";
    let (stable, completions) = bpe
        .try_encode_unstable(text, &HashSet::from([ENDOFTEXT]))
        .unwrap();
    assert_eq!(stable, bpe.encode_with_special_tokens(text));
    assert!(completions.is_empty());
}

#[test]
fn checked_encoding_propagates_regex_errors() {
    // The backreference forces backtracking. The final c prevents a full match.
    let bpe = CoreBPE::new(Default::default(), Default::default(), r"^(a|aa)+\1$").unwrap();
    let input = "a".repeat(40) + "c";
    let expected = bpe.encode(&input, &HashSet::new()).unwrap_err();
    let actual = bpe
        .try_encode_unstable(&input, &HashSet::new())
        .unwrap_err();
    assert_eq!(actual.message, expected.message);
}
