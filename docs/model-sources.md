# Model catalog sources

Checked 2026-12-31. The [catalog](../tiktoken-rs/src/catalog/data.rs) describes
local text tokenization. Model availability, account access and endpoint
support are separate questions. See [updating model support](../CONTRIBUTING.md#updating-model-support).

## Encoding

- [Upstream tiktoken](https://github.com/openai/tiktoken/blob/79dc2c0533685b893616c78160b5d9e40876e724/tiktoken/model.py)
  matched the vendored 0.14.0 mapping file. CI checks those upstream names and prefixes.
- [OpenAI's tokenizer](https://developers.openai.com/api/docs/tokenizer) groups GPT-6.x with GPT-5.x,
  o1 and o3. Using o200k_base for GPT-6 is a local inference from this grouping.
  Recheck it when upstream adds explicit GPT-6 entries. The bare gpt-6 name
  is a family shorthand. The [OpenAI SDK](https://github.com/openai/openai-python/blob/3b72e6a13e23e746405fd3fe0b30746cda2c5532/src/openai/types/shared/chat_model.py)
  also contains retired IDs and compatibility names, so membership alone does not establish availability.
- A prefix can match a hypothetical ID. Register a preview only when the publisher
  has provided a public ID, limits and enough information to resolve its tokenizer.

## Limits

Use the [model reference](https://developers.openai.com/api/docs/models) page
for each ID. Check the API context window separately from maximum output tokens,
product-specific defaults, pricing thresholds and rate limits.

| Group | Reference and exceptions |
| --- | --- |
| GPT-6 | [Astra](https://developers.openai.com/api/docs/models/gpt-6.3-astra), [Sol](https://developers.openai.com/api/docs/models/gpt-6.2-sol), [Terra](https://developers.openai.com/api/docs/models/gpt-6.1-terra) and [Luna](https://developers.openai.com/api/docs/models/gpt-6-luna) list 1,050,000. |
| GPT-5 | [5.5](https://developers.openai.com/api/docs/models/gpt-5.5) and [5.6 Sol](https://developers.openai.com/api/docs/models/gpt-5.6-sol) list 1,050,000. [5.6 Cyber](https://developers.openai.com/api/docs/models/gpt-5.6-cyber), [5.4 mini](https://developers.openai.com/api/docs/models/gpt-5.4-mini) and [5.4 nano](https://developers.openai.com/api/docs/models/gpt-5.4-nano) list 400,000. |
| Chat aliases | [5](https://developers.openai.com/api/docs/models/gpt-5-chat-latest), [5.1](https://developers.openai.com/api/docs/models/gpt-5.1-chat-latest), [5.2](https://developers.openai.com/api/docs/models/gpt-5.2-chat-latest) and [5.3](https://developers.openai.com/api/docs/models/gpt-5.3-chat-latest) Chat list 128,000. |
| Codex and reasoning | [Codex Spark preview](https://openai.com/index/introducing-gpt-5-3-codex-spark/) uses 128K. [5.3 Codex](https://developers.openai.com/api/docs/models/gpt-5.3-codex) lists 400,000. [o3](https://developers.openai.com/api/docs/models/o3) and [o4-mini](https://developers.openai.com/api/docs/models/o4-mini) list 200,000. |
| GPT-4o | [Realtime](https://developers.openai.com/api/docs/models/gpt-4o-realtime-preview) lists 32,000. [Mini Realtime](https://developers.openai.com/api/docs/models/gpt-4o-mini-realtime-preview) and [Transcribe](https://developers.openai.com/api/docs/models/gpt-4o-transcribe) list 16,000. [Search preview](https://developers.openai.com/api/docs/models/gpt-4o-search-preview) lists 128,000. |
| Input-only limits | [Embedding inputs](https://developers.openai.com/api/docs/guides/embeddings) allow 8,192 tokens. [GPT-4o mini TTS](https://developers.openai.com/api/docs/models/gpt-4o-mini-tts) accepts 2,000 text tokens. These limits do not describe audio token usage. |
| GPT-2 | [OpenAI’s original implementation](https://github.com/openai/gpt-2/blob/master/src/model.py) sets `n_ctx` to 1,024 for both local aliases. |
| Retired snapshots | The [archived OpenAI reference](https://github.com/openai/openai-cookbook/blob/52f70832e0cc5ef74847685abf28fda0f08d16ee/examples/data/parsed_pdf_docs.json) documents GPT-4 Vision preview and the different 0613 GPT-3.5 Turbo windows. The March 0301 value uses the [historical 4K limit](https://learn.microsoft.com/en-us/answers/questions/1356487/what-is-the-exact-maximum-input-tokens-of-azure-gp). |

Older GPT-3 and Codex fallback values are retained for compatibility where
the current OpenAI reference no longer documents a window. Some legacy
encodings have no known context limit. Those return `None`. A successful
encoding lookup does not certify a context limit.

## Open-weight models

- The published `tokenizer.json` files for [Safeguard 20B](https://huggingface.co/openai/gpt-oss-safeguard-20b/tree/8a11e17b25c973a24099d4016bf2e17dd7ec1574)
  and [Safeguard 120B](https://huggingface.co/openai/gpt-oss-safeguard-120b/tree/3c7391182603991a904031244e7822488c67796d)
  have the same SHA-256 as [GPT-OSS 20B](https://huggingface.co/openai/gpt-oss-20b/tree/6cee5e81ee83917806bbde320786a8fb61efebee).
  Both configs set `max_position_embeddings` to 131,072.
- EleutherAI GPT-Neo [125M](https://huggingface.co/EleutherAI/gpt-neo-125m/tree/21def0189f5705e2521767faed922f1f15e7d7db),
  [1.3B](https://huggingface.co/EleutherAI/gpt-neo-1.3B/tree/dbe59a7f4a88d01d1ba9798d78dbe3fe038792c8)
  and [2.7B](https://huggingface.co/EleutherAI/gpt-neo-2.7B/tree/e24fa291132763e59f4a5422741b424fb5d59056)
  have 2,048 positions. Their parsed vocabularies and ordered merges match
  `assets/encoder.json` and `assets/vocab.bpe` in the crate. These exact IDs
  are local additions. Check added tokens and whitespace handling before
  extending the mapping to other models.

The four GPT-OSS checkpoints also accept the full `openai/` IDs.
[`openai/gpt-oss-120b`](https://huggingface.co/openai/gpt-oss-120b/tree/b5c939de8f754692c1647ca79fbf85e8c1e70f8a) shares the tokenizer digest and 131,072-position limit.

The following families use the GPT-2 vocabulary, ordered merges and
`<|endoftext|>` ID 50256. Check the model config for position limits.
The links pin representative publisher files for each family.

- 1,024 positions — [`openai-community/gpt2`](https://huggingface.co/openai-community/gpt2/tree/607a30d783dfa663caf39e06633721c8d4cfcd7e),
  [`distilbert/distilgpt2`](https://huggingface.co/distilbert/distilgpt2/tree/2290a62682d06624634c1f46a6ad5be0f47f38aa),
  [`microsoft/DialoGPT-medium`](https://huggingface.co/microsoft/DialoGPT-medium/tree/7b40bb0f92c45fefa957d088000d8648e5c7fa33) and
  [`sshleifer/tiny-gpt2`](https://huggingface.co/sshleifer/tiny-gpt2/tree/5f91d94bd9cd7190a9f3216ff93cd1dd95f2c7be). DialoGPT’s chat template appends an end-of-text
  token to each message. The library does not apply that template.
- 2,048 positions — [`cerebras-archive/Cerebras-GPT-13B`](https://huggingface.co/cerebras-archive/Cerebras-GPT-13B/tree/a275d306d1931dfc06486d54e3f48746b08dfcdd)
  and [`roneneldan/TinyStories-33M`](https://huggingface.co/roneneldan/TinyStories-33M/tree/2ad0a164221b7c4d21cac7c46aec74f6f98dbfc8).
  All 14 TinyStories checkpoints share GPT-Neo 125M’s `tokenizer.json`.
  The one-layer instruction checkpoint uses the publisher spelling
  [`roneneldan/TinyStories-Instuct-1Layer-21M`](https://huggingface.co/roneneldan/TinyStories-Instuct-1Layer-21M/tree/1132ffe264bcb45bd0cb86c370f41e7442fdcef1).
