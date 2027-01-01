mod workflows;

use std::sync::{LazyLock, OnceLock};
use tiktoken_rs::{
    ChatCompletionRequestMessage, CoreBPE, cl100k_base, cl100k_base_singleton,
    num_tokens_from_messages, o200k_base, o200k_base_singleton,
};

const TEXT: &str = include_str!("../../../fixtures/mixed.txt");
pub const LIMIT: usize = 300;
static DOCUMENT: LazyLock<String> = LazyLock::new(|| TEXT.repeat(2048));
static REPEATED: LazyLock<String> = LazyLock::new(|| "x".repeat(4096));

#[derive(Clone, Copy, Debug)]
pub enum Encoding {
    Cl100k,
    O200k,
}

#[derive(Clone, Copy, Debug)]
pub enum Corpus {
    Mixed,
    Mixed256,
    Coding,
    I18n,
    Office,
}

impl Corpus {
    fn text(self) -> &'static str {
        static CODING: LazyLock<String> = LazyLock::new(workflows::coding);
        static I18N: LazyLock<String> = LazyLock::new(workflows::i18n);
        static OFFICE: LazyLock<String> = LazyLock::new(workflows::office);
        match self {
            Self::Mixed => TEXT,
            Self::Mixed256 => &DOCUMENT[..TEXT.len() * 256],
            Self::Coding => &CODING,
            Self::I18n => &I18N,
            Self::Office => &OFFICE,
        }
    }
}

pub struct Input {
    pub bpe: &'static CoreBPE,
    pub text: &'static str,
    pub tokens: Vec<u32>,
}

impl Encoding {
    pub fn build(self) -> CoreBPE {
        match self {
            Self::Cl100k => cl100k_base().unwrap(),
            Self::O200k => o200k_base().unwrap(),
        }
    }

    fn bpe(self) -> &'static CoreBPE {
        match self {
            Self::Cl100k => cl100k_base_singleton(),
            Self::O200k => o200k_base_singleton(),
        }
    }

    pub fn input(self, corpus: Corpus) -> &'static Input {
        static INPUTS: [[OnceLock<Input>; 5]; 2] = [const { [const { OnceLock::new() }; 5] }; 2];
        INPUTS[self as usize][corpus as usize].get_or_init(|| self.prepare(corpus))
    }

    fn prepare(self, corpus: Corpus) -> Input {
        let bpe = self.bpe();
        let text = corpus.text();
        let tokens = bpe.encode_ordinary(text);
        if matches!(corpus, Corpus::Mixed) {
            let ids = match self {
                Self::Cl100k => include_str!("../../../fixtures/cl100k_base.json"),
                Self::O200k => include_str!("../../../fixtures/o200k_base.json"),
            };
            assert_eq!(tokens, serde_json::from_str::<Vec<u32>>(ids).unwrap());
            let special = bpe.encode_with_special_tokens(text);
            assert_ne!(special, tokens);
            assert_eq!(bpe.decode(&special).unwrap(), text);
        }
        assert_eq!(bpe.count_ordinary(text), tokens.len());
        assert_eq!(bpe.decode(&tokens).unwrap(), text);
        Input { bpe, text, tokens }
    }

    pub fn bounded(self, copies: usize) -> (&'static CoreBPE, &'static str) {
        let bpe = self.bpe();
        let text = &DOCUMENT[..TEXT.len() * copies];
        let expected = (copies == 1).then(|| bpe.encode_ordinary(TEXT).len());
        assert_eq!(bpe.count_ordinary_up_to(text, LIMIT), expected);
        (bpe, text)
    }

    pub fn merge(self, bytes: usize) -> (&'static CoreBPE, &'static str) {
        let bpe = self.bpe();
        let text = &REPEATED[..bytes];
        assert_eq!(bpe.decode(&bpe.encode_ordinary(text)).unwrap(), text);
        (bpe, text)
    }
}

pub fn messages() -> &'static [ChatCompletionRequestMessage] {
    static MESSAGES: LazyLock<[ChatCompletionRequestMessage; 1]> = LazyLock::new(|| {
        let messages = [ChatCompletionRequestMessage {
            role: "user".into(),
            content: Some(TEXT.into()),
            ..Default::default()
        }];
        // Three framing tokens, one role token and three for reply priming.
        let expected = 7 + o200k_base_singleton().count_with_special_tokens(TEXT);
        assert_eq!(
            num_tokens_from_messages("gpt-4o", &messages).unwrap(),
            expected
        );
        messages
    });
    &*MESSAGES
}
