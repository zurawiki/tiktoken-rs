use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use tiktoken_rs::{cl100k_base_singleton, o200k_base_singleton};

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn ordinary_encoding_and_counts_agree(
        text in prop_oneof![
            any::<String>(),
            (0usize..256).prop_map(|n| "x".repeat(n)),
            "[a-zA-Z0-9 \t\r\n]{0,256}",
        ],
        limit in 0usize..256,
    ) {
        for bpe in [cl100k_base_singleton(), o200k_base_singleton()] {
            let tokens = bpe.encode_ordinary(&text);
            prop_assert_eq!(bpe.decode(&tokens).unwrap(), text.as_str());
            let len = tokens.len();
            prop_assert_eq!(bpe.count_ordinary(&text), len);
            for bound in [limit, len, len.saturating_sub(1)] {
                prop_assert_eq!(
                    bpe.count_ordinary_up_to(&text, bound),
                    (len <= bound).then_some(len)
                );
            }
        }
    }
}
