## `tiktoken-rs`

[![Github Contributors](https://img.shields.io/github/contributors/zurawiki/tiktoken-rs.svg)](https://github.com/zurawiki/tiktoken-rs/graphs/contributors)
[![Github Stars](https://img.shields.io/github/stars/zurawiki/tiktoken-rs.svg)](https://github.com/zurawiki/tiktoken-rs/stargazers)
[![CI](https://github.com/zurawiki/tiktoken-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/zurawiki/tiktoken-rs/actions/workflows/ci.yml)

[![crates.io status](https://img.shields.io/crates/v/tiktoken-rs.svg)](https://crates.io/crates/tiktoken-rs)
[![crates.io downloads](https://img.shields.io/crates/d/tiktoken-rs.svg)](https://crates.io/crates/tiktoken-rs)
[![Rust dependency status](https://deps.rs/repo/github/zurawiki/tiktoken-rs/status.svg)](https://deps.rs/repo/github/zurawiki/tiktoken-rs)

Rust library for tokenizing text with OpenAI models using tiktoken.

This library provides a set of ready-made tokenizer libraries for working with GPT, tiktoken and related OpenAI models. Use cases cover tokenizing and counting tokens in text inputs.

This library is built on top of the `tiktoken` library and includes some additional features and enhancements for ease of use with Rust code.

Supported OpenAI models include GPT-6.3 Astra, GPT-6 Luna, GPT-5.6 Sol, GPT-5.4, GPT-5, GPT-4.1, GPT-4o, o1, o3, o4-mini, and gpt-oss models.

This crate supports OpenAI encodings and selected third-party models that share
them. For other vocabularies such as Llama’s, see [Hugging Face `tokenizers`](https://crates.io/crates/tokenizers).

## Command line

The optional `cli` feature builds the `tiktoken` executable. From the repository root, run
`cargo install --path tiktoken-rs --features cli`. For a published version with this
feature, use `cargo install tiktoken-rs --features cli`.

```sh
printf 'hello world' | tiktoken
# 2
tiktoken count --text 'hello world'
tiktoken count -m gpt-4o -o json prompt.txt
tiktoken count -- -filename
tiktoken encode -m gpt2 -t 'hello world' -o json
# [31373,995]
tiktoken decode -m gpt2 -t '31373 995'
# hello world
tiktoken encode -m gpt-4o prompt.txt | tiktoken decode -m gpt-4o | cmp prompt.txt -
tiktoken encode -e o200k_base prompt.txt | tiktoken decode -e o200k_base
tiktoken get encodings
tiktoken get models
tiktoken get models -o wide
tiktoken get models -o json
```

With piped or redirected stdin, bare `tiktoken` is shorthand for `tiktoken count`.
You can also omit `count` before its options, as in `echo 'Hello world' | tiktoken -m gpt2`.
`count` reads one UTF-8 file, standard input (no file or `-`), or literal text
(`-t` / `--text`). It reads the entire input into memory, preserves whitespace,
and counts special-token spellings as ordinary text. It defaults to `gpt-6.3-astra` (`o200k_base`).
Choose a model with `-m` / `--model` or an encoding with `-e` / `--encoding`
(alias `--tokenizer`). Supplying both is a usage error. If you omit both,
the command names the assumed model and encoding on stderr. Selecting
an encoding directly leaves the model and context fields `null` in count JSON.
If the library estimates an unlisted GPT version from an earlier release,
the CLI names that release on stderr.

The default output is a single decimal count. With `-o json`, the command returns
`model`, `encoding`, `token_count`, `context_size`, `remaining_tokens`, and `usage_percentage`.
Remaining capacity excludes chat framing and bottoms out at zero. Usage can
exceed 100%. Unknown context sizes and their derived fields are `null`.

`encode` prints space-separated token IDs or a JSON array with `-o json`.
`decode` accepts either format and writes the original UTF-8 text without
adding a newline. Use the same encoding on both sides. IDs alone cannot
identify the vocabulary. For a JSON string, use `decode -o json`.

`get models` lists registered names and aliases in sorted order. Dated snapshots
recognized only by prefix are omitted. Use `-o wide` for a tab-separated table
or `-o json` for an array of objects with `name`, `encoding` and `context_size`.

Diagnostics go to standard error. Exit codes are 0 for success, 1 for input,
output or model errors, and 2 for invalid command syntax.

# Examples

For full working examples for all supported features, see the [examples](https://github.com/zurawiki/tiktoken-rs/tree/main/tiktoken-rs/examples) directory in the repository.

# Usage

Add the library to your project:

```sh
cargo add tiktoken-rs
```

Use the examples below in your Rust code.

## Counting tokens

```rust
use tiktoken_rs::o200k_base;

let bpe = o200k_base().unwrap();
let tokens = bpe.encode_with_special_tokens(
  "This is a sentence   with spaces"
);
println!("Token count: {}", tokens.len());
```

For repeated calls, use the singleton to avoid re-initializing the tokenizer:

```rust
use tiktoken_rs::o200k_base_singleton;

let bpe = o200k_base_singleton();
let tokens = bpe.encode_with_special_tokens(
  "This is a sentence   with spaces"
);
println!("Token count: {}", tokens.len());
```

To check a token budget, use `bpe.count_ordinary_up_to(text, limit)`. It returns
`Some(exact_count)` when the text fits (including at the limit) and `None` when
the count exceeds the limit. It treats markers such as `<|endoftext|>` as ordinary text.

## Encoding text

`CoreBPE::encode` mirrors upstream `tiktoken` and returns a `Result`.
Propagate or unwrap the result before using the tokens:

```rust
use tiktoken_rs::o200k_base;

let bpe = o200k_base().unwrap();
let allowed = bpe.special_tokens();
let (tokens, last_piece_token_len) = bpe.encode("hello <|endoftext|>", &allowed).unwrap();
```

The generic `encode_as` and `count` helpers also return `Result`.
The crate requires Rust 1.85 or newer.

## Encoding incomplete text

For streaming input, `CoreBPE::try_encode_unstable` returns stable token IDs and
possible completions of the unfinished suffix. It replaces `_encode_unstable_native`,
deprecated in 0.12.2. The tuple is unchanged. Handle the new `Result` with `?`.

```rust
use tiktoken_rs::cl100k_base_singleton;

let bpe = cl100k_base_singleton();
let (stable, completions) = bpe.try_encode_unstable("hello wor", &Default::default())?;
# Ok::<(), tiktoken_rs::EncodeError>(())
```

## Decoding externally supplied token IDs

`CoreBPE::try_decode_native_and_split` decodes token IDs into byte chunks in input
order, preserving token boundaries. Each iterator item is a
`Result<Vec<u8>, DecodeKeyError>`; an unknown ID yields a `DecodeKeyError`.
Handle each result individually, or collect into `Result<Vec<_>, _>` to stop at
the first error.

```rust
use tiktoken_rs::cl100k_base_singleton;

let bpe = cl100k_base_singleton();
let tokens = bpe.encode_ordinary("hello world");
let pieces = bpe.try_decode_native_and_split(tokens)
    .collect::<Result<Vec<_>, _>>()?;
# Ok::<(), tiktoken_rs::DecodeKeyError>(())
```

## Estimating remaining context for a chat completion request

`get_chat_completion_max_tokens` estimates the context capacity available after
accounting for the input messages. Cap the result at the model's documented
maximum output length before setting `max_tokens` or `max_completion_tokens`.
Context windows and output limits are listed in the
[OpenAI model documentation](https://developers.openai.com/api/docs/models).

```rust
use tiktoken_rs::{get_chat_completion_max_tokens, ChatCompletionRequestMessage};

let messages = vec![
    ChatCompletionRequestMessage {
        content: Some("You are a helpful assistant that only speaks French.".to_string()),
        role: "system".to_string(),
        ..Default::default()
    },
    ChatCompletionRequestMessage {
        content: Some("Hello, how are you?".to_string()),
        role: "user".to_string(),
        ..Default::default()
    },
    ChatCompletionRequestMessage {
        content: Some("Parlez-vous francais?".to_string()),
        role: "system".to_string(),
        ..Default::default()
    },
];
let remaining_context = get_chat_completion_max_tokens("o1-mini", &messages).unwrap();
println!("Remaining context: {}", remaining_context);
```

## Estimating remaining context for a chat completion request with [async-openai](https://crates.io/crates/async-openai)

Enable the `async-openai` feature in your `Cargo.toml` file.

The counting and budget helpers support text-only messages. Images, audio, and
files, including assistant audio references, return an error because BPE text
encoding cannot account for their token usage. Message framing and tool-call
overhead are estimates; tool definitions are not included in the count.

```rust
# #[cfg(feature = "async-openai")]
# {
use tiktoken_rs::async_openai::get_chat_completion_max_tokens;
use async_openai::types::chat::{
    ChatCompletionRequestMessage, ChatCompletionRequestSystemMessage,
    ChatCompletionRequestSystemMessageContent, ChatCompletionRequestUserMessage,
    ChatCompletionRequestUserMessageContent,
};

let messages = vec![
    ChatCompletionRequestMessage::System(ChatCompletionRequestSystemMessage {
        content: ChatCompletionRequestSystemMessageContent::Text(
            "You are a helpful assistant that only speaks French.".to_string(),
        ),
        name: None,
    }),
    ChatCompletionRequestMessage::User(ChatCompletionRequestUserMessage {
        content: ChatCompletionRequestUserMessageContent::Text(
            "Hello, how are you?".to_string(),
        ),
        name: None,
    }),
];
let remaining_context = get_chat_completion_max_tokens("o1-mini", &messages).unwrap();
println!("Remaining context: {}", remaining_context);
# }
```

The following models share the encodings bundled with `tiktoken-rs`.

| Encoding name           | Example models                                                                           |
| ----------------------- | ---------------------------------------------------------------------------------------- |
| `o200k_harmony`         | `gpt-oss-20b`, `gpt-oss-120b`, `gpt-oss-safeguard-20b`, `gpt-oss-safeguard-120b`         |
| `o200k_base`            | GPT-6 and GPT-5 series, `o1`/`o3`/`o4` series, `gpt-4o`, `gpt-4.5`, `gpt-4.1`, `codex-*` |
| `cl100k_base`           | `gpt-4`, `gpt-3.5-turbo`, `text-embedding-ada-002`, `text-embedding-3-*`                 |
| `p50k_base`             | Code models, `text-davinci-002`, `text-davinci-003`                                      |
| `p50k_edit`             | Edit models like `text-davinci-edit-001`, `code-davinci-edit-001`                        |
| `r50k_base` (or `gpt2`) | GPT-3 models like `davinci`, EleutherAI GPT-Neo                                          |

Use the exact, case-sensitive checkpoint ID from [`tokenizer::model_names`],
such as `openai/gpt-oss-20b`, `microsoft/DialoGPT-medium` or
`roneneldan/TinyStories-33M`. Token counts cover the supplied text. Apply
any model-specific chat template before counting formatted conversations.

### Context sizes

Registered releases and supported dated snapshots take priority. For an
unlisted GPT version from 5.4 onward, the library can reuse the newest
earlier model with the same variant, up to one major generation beyond the
catalog. For example, a hypothetical newer `-mini` inherits a previous
`-mini` window. The base, `-chat-latest`, and `-codex-spark` variants are
matched separately. Fine-tuned IDs use their base model.

Use [`model::estimated_from`] to inspect the source of a version estimate.
Existing family prefix rules still apply if there is no matching release.
Inferred names stay out of [`tokenizer::model_names`]. Verify the encoding
and context window before relying on an estimate for a hard budget.

The [OpenAI tokenizer](https://developers.openai.com/api/docs/tokenizer)
groups GPT-6.x with GPT-5.x. This crate maps those families to `o200k_base`.
GPT-6 support extends the mappings in upstream tiktoken 0.14.0.

The table lists examples. Check the exact model ID with `get_context_size`.
A family fallback is an estimate. A recognized name may refer to a retired
model, a preview, or a model with restricted access. Token counts apply to
text only. For embeddings and text-to-speech, the limit is the text input cap.

| Model                                                                                    | Context window |
| ---------------------------------------------------------------------------------------- | -------------- |
| `gpt-6*`                                                                                 | 1,050,000      |
| `gpt-5.6-sol`, `gpt-5.6-luna`, `gpt-5.6-terra`                                           | 1,050,000      |
| `gpt-5.5`, `gpt-5.5-pro`                                                                 | 1,050,000      |
| `gpt-5.4`, `gpt-5.4-pro`                                                                 | 1,050,000      |
| `gpt-4.1`, `gpt-4.1-mini`, `gpt-4.1-nano`                                                | 1,047,576      |
| `gpt-5`, `gpt-5-mini`, `gpt-5-nano`, `gpt-5.4-mini`, `gpt-5.4-nano`                      | 400,000        |
| `o1`, `o3`, `o3-mini`, `o3-pro`, `o4-mini`                                               | 200,000        |
| `codex-mini`                                                                             | 200,000        |
| GPT-OSS and GPT-OSS Safeguard                                                            | 131,072        |
| `gpt-4o`, `gpt-4o-mini`                                                                  | 128,000        |
| `o1-mini`, `gpt-5.3-codex-spark`                                                         | 128,000        |
| `gpt-5-chat-latest`, `gpt-5.1-chat-latest`, `gpt-5.2-chat-latest`, `gpt-5.3-chat-latest` | 128,000        |
| `gpt-4o-realtime-preview`                                                                | 32,000         |
| `gpt-3.5-turbo`                                                                          | 16,385         |
| `gpt-4o-mini-realtime-preview`, `gpt-4o-transcribe`                                      | 16,000         |
| `gpt-4`, `text-embedding-3-small`, `text-embedding-3-large`                              | 8,192          |
| `gpt-3.5-turbo-0301`, `gpt-3.5-turbo-0613`                                               | 4,096          |
| EleutherAI GPT-Neo, Cerebras-GPT, TinyStories and TinyStories-Instruct                   | 2,048          |
| `gpt-4o-mini-tts`                                                                        | 2,000          |
| GPT-2, DistilGPT2, DialoGPT and `sshleifer/tiny-gpt2`                                    | 1,024          |

See the [examples](https://github.com/zurawiki/tiktoken-rs/tree/main/tiktoken-rs/examples) in the repo for use cases. For more context on the different tokenizers, see the [OpenAI Cookbook](https://github.com/openai/openai-cookbook/blob/66b988407d8d13cad5060a881dc8c892141f2d5c/examples/How_to_count_tokens_with_tiktoken.ipynb)

# Encountered any bugs?

If you encounter any bugs or have any suggestions for improvements, please open an issue on the repository.

# Acknowledgements

Thanks @spolu for the original code, and `.tiktoken` files.

# License

This project is licensed under the [MIT License](./LICENSE).
