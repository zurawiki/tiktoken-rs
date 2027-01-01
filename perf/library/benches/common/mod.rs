use std::sync::LazyLock;
use tiktoken_rs::{CoreBPE, cl100k_base_singleton, o200k_base_singleton};

pub const TEXT: &str = include_str!("../../../fixtures/mixed.txt");

pub struct Input {
    pub bpe: &'static CoreBPE,
    pub tokens: Vec<u32>,
}

impl Input {
    fn new(bpe: &'static CoreBPE, ids: &str) -> Self {
        let tokens: Vec<u32> = serde_json::from_str(ids).unwrap();
        assert_eq!(bpe.encode_ordinary(TEXT), tokens);
        assert_eq!(bpe.count_ordinary(TEXT), tokens.len());
        assert_eq!(bpe.decode(&tokens).unwrap(), TEXT);
        Self { bpe, tokens }
    }
}

pub static CL100K: LazyLock<Input> = LazyLock::new(|| {
    Input::new(
        cl100k_base_singleton(),
        include_str!("../../../fixtures/cl100k_base.json"),
    )
});
pub static O200K: LazyLock<Input> = LazyLock::new(|| {
    Input::new(
        o200k_base_singleton(),
        include_str!("../../../fixtures/o200k_base.json"),
    )
});
