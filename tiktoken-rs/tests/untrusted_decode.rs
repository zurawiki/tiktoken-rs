use tiktoken_rs::{Rank, cl100k_base_singleton};

#[test]
fn split_decode_reports_unknown_tokens_without_losing_valid_neighbors() {
    let bpe = cl100k_base_singleton();
    let valid = bpe.encode_with_special_tokens("hello <|endoftext|>");
    let mut tokens = valid.clone();
    tokens.insert(1, Rank::MAX);

    let mut decoded = bpe.try_decode_native_and_split(tokens);
    assert_eq!(
        decoded.next().unwrap().unwrap(),
        bpe.decode_bytes(&valid[..1]).unwrap()
    );
    assert_eq!(decoded.next().unwrap().unwrap_err().token, Rank::MAX);
    let remaining: Vec<u8> = decoded.collect::<Result<Vec<_>, _>>().unwrap().concat();
    assert_eq!(remaining, bpe.decode_bytes(&valid[1..]).unwrap());
}

#[test]
fn split_decode_can_collect_errors_and_empty_input() {
    let bpe = cl100k_base_singleton();
    let result = bpe
        .try_decode_native_and_split(vec![Rank::MAX])
        .collect::<Result<Vec<_>, _>>();
    assert_eq!(result.unwrap_err().token, Rank::MAX);
    assert!(
        bpe.try_decode_native_and_split(vec![])
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn split_decode_preserves_the_published_iterator_type_and_boundaries() {
    let bpe = cl100k_base_singleton();
    let tokens = bpe.encode_with_special_tokens("hello <|endoftext|>世界");
    #[allow(deprecated)] // Check the published 0.12 iterator type.
    let pieces: Vec<Vec<u8>> = bpe._decode_native_and_split(tokens.clone()).collect();
    assert_eq!(pieces.len(), tokens.len());
    for (piece, id) in pieces.iter().zip(tokens) {
        assert_eq!(*piece, bpe.decode_bytes(&[id]).unwrap());
    }
}
