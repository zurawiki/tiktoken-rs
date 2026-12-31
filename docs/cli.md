# tiktoken command specification

This describes the optional `cli` feature of `tiktoken-rs`. The last section
is a proposal for review. All earlier sections describe the current draft.

## Commands and defaults

```text
tiktoken count [-m MODEL] [-o plain|json] [-t TEXT | [--] FILE]
tiktoken encode [-m MODEL] [-o plain|json] [-t TEXT | [--] FILE]
tiktoken decode [-m MODEL] [-o plain|json] [-t IDS | [--] FILE]
tiktoken get models [-o name|wide|json]
tiktoken help [COMMAND ...]
tiktoken -h | --help
tiktoken -V | --version
```

`tiktoken count` resolves `gpt-6.3-astra` to `o200k_base`, reads stdin until EOF,
and prints a decimal count. The library itself requires an explicit model or
tokenizer. The CLI default is fixed and independent of installed model lists,
environment variables and configuration files.

| Scope | Short | Long | Default | Meaning |
| --- | --- | --- | --- | --- |
| count, encode, decode | -m | --model MODEL | gpt-6.3-astra | Case-sensitive model name, snapshot or fine-tuned ID |
| count, encode, decode | -t | --text TEXT | absent | One literal argument, including an empty string |
| count, encode, decode | -o | --output FORMAT | plain | plain or json |
| get models | -o | --output FORMAT | name | name, wide or json |
| Any command | -h | --help | | Show help for that command and exit |
| Root | -V | --version | | Print the package version and exit |

Options belong to their command. Place output flags after the resource, as in `get models -o json`.
Long options accept a separate value or `--option=value`. Repeated value flags,
extra operands, unknown formats and missing subcommands are usage errors.
With no arguments, `tiktoken` runs `count` when stdin is piped or redirected.
On an interactive terminal a bare invocation displays usage and exits 2.
Leading count options (`-m`, `-o`, `-t` or their long forms), `-` and `--`
also imply `count`. For example, `echo 'Hello world' | tiktoken -m gpt2`
counts three tokens including the newline. Use `count FILE` or `-- FILE`
for a filename in first position.

## Tokenizer selection

The adapter calls [bpe_for_model](../tiktoken-rs/src/api.rs). The library owns
[model matching](../tiktoken-rs/src/catalog/mod.rs) and the cached tokenizer
instances. These examples refer to the mappings in this repository.

| Encoding | Example selectors for --model |
| --- | --- |
| o200k_base | gpt-6.3-astra (default), gpt-6-luna, gpt-4.1, gpt-4o, gpt-5, o1, o3, o4-mini |
| o200k_harmony | gpt-oss-20b, gpt-oss-120b |
| cl100k_base | gpt-4, gpt-4-turbo, gpt-3.5-turbo, text-embedding-3-small |
| p50k_base | text-davinci-003, code-davinci-002 |
| p50k_edit | text-davinci-edit-001, code-davinci-edit-001 |
| r50k_base | davinci, ada, gpt2, gpt-2 |

`gpt2` and `gpt-2` resolve to the library's Gpt2 variant, which shares the
r50k_base instance. The full set of exact model names comes from `get models`.

1. For `ft:BASE:...`, resolve BASE. Retain the supplied ID for count JSON.
2. Try an exact name, then a registered release with a dated snapshot suffix,
   then a [version estimate](../tiktoken-rs/src/catalog/estimate.rs) from the most
   recent matching GPT variant. Finally, try the longest matching tokenizer prefix in the [catalog](../tiktoken-rs/src/catalog/data.rs). Prefix matches can accept unlisted or future names.
3. If there is no mapping, fail with exit 1 before opening a file or reading
   stdin. Never guess an encoding from a context window or silently fall back.
4. Use the cached tokenizer for the selected operation. For count JSON, independently look
   up [context capacity](../tiktoken-rs/src/model.rs). A known tokenizer with an
   unknown window still produces a valid count. For example, `code-search-ada-code-001` has no
   window here. The reverse case, such as `gpt-4.5` in this revision, fails at step 3.

## Input contract

| Arguments after count, encode or decode | Source |
| --- | --- |
| none or `-` | stdin, including interactive input until EOF |
| `prompt.txt` | File relative to the working directory |
| `-- -prompt.txt` | Filename beginning with a dash |
| `./-` | File literally named - |
| `--text 'a b'` | One literal string with a space |
| `--text=-x` | Literal beginning with a dash |
| `--text ''` | Empty input, count 0 |
| `--text hi file`, `--text hi -`, or `a b` | Usage error, exit 2 |

Exactly one input is read in full as UTF-8. Files and literal text ignore
piped stdin. No trimming, newline insertion, Unicode normalization, or splitting
at line boundaries occurs. Special-token spellings such as `<|endoftext|>`
count as ordinary text. Use `printf %s` to avoid an extra trailing newline.
This counts input text only. Chat framing, tool schemas and output limits are
outside this command's scope.

## Round-trip UTF-8 text

Use the same model on both sides. Token IDs carry no model information.
A different vocabulary can turn valid IDs into unrelated text.

```sh
tiktoken encode -m gpt2 -t 'hello world'
# 31373 995
tiktoken encode -m gpt2 -o json -t 'hello world'
# [31373,995]
tiktoken decode -m gpt2 -t '[31373,995]' -o json
# "hello world"
tiktoken encode -m gpt-4o prompt.txt | tiktoken decode -m gpt-4o | cmp prompt.txt -
```

`encode` treats special-token spellings as ordinary text. It emits one line
of space-separated decimal IDs, or a JSON array with `-o json`. Empty input
produces an empty line or `[]`.

`decode` accepts whitespace-separated unsigned IDs or a JSON array. It
decodes the entire sequence before validating UTF-8, since one character
can span several tokens. Malformed input, unknown IDs and invalid UTF-8
exit 1 without partial output. Plain output preserves all original bytes,
including a missing final newline. Use `-o json` for a JSON string instead.
Round trips preserve text. Arbitrary ID sequences can encode the same
text, so encoding decoded IDs may produce a different sequence.

## Output and errors

Successful output goes to stdout with one final newline except for plain decoded text. No progress messages
or prompts are printed. Counts use the following formats.

- `plain` prints an unsigned decimal integer.
- `json` prints one compact object. For example,
  `printf 'Hello, world!' | tiktoken count -m gpt-4 -o json` produces

```json
{"model":"gpt-4","token_count":4,"context_size":8192,"remaining_tokens":8188,"usage_percentage":0.048828125}
```

`remaining_tokens` is max(context_size − token_count, 0). It describes remaining
context capacity. `usage_percentage` is 100 × token_count / context_size and
may exceed 100. A zero window yields a null percentage. An unknown window
yields null for all three capacity fields. Over-budget inputs still succeed.

`get models` reads no text and initializes no BPE. It sorts exact registered
names and aliases lexicographically. Estimated names and prefix-only matches are omitted.

| Format | Output |
| --- | --- |
| name | One name per line, no header |
| wide | Tab-separated MODEL and CONTEXT columns with header, - for unknown |
| json | Array of objects with name (string) and context_size (integer or null) |

| Exit | Meaning |
| --- | --- |
| 0 | Success, explicit help/version, or a downstream reader closing the result pipe |
| 1 | Model lookup, input, invalid UTF-8 or other output failure |
| 2 | Command-line syntax error |

When `count`, `encode` or `decode` runs without `--model`, it writes one warning to stderr before
reading input. Explicitly selecting any model, including the default, suppresses
this warning. Help, version and catalog commands never assume a model.

```text
tiktoken count: warning: no model specified, assuming gpt-6.3-astra
```

A version estimate produces a separate stderr warning naming the earlier
release. For example, a hypothetical `gpt-6.4-mini` inherits the tokenizer
and window of `gpt-5.4-mini`. Count JSON retains the requested ID. Existing prefix
matches alone do not trigger this warning.

In a pipeline each command names itself in its own warning. The two warnings
can arrive in either order. Pass the same explicit model to both commands
to suppress default warnings. Plain decode preserves the final newline
exactly, so shells such as zsh may display a marker after unterminated text.

On color-capable terminals the `warning:` label appears in bold yellow.
Redirected stderr stays plain by default. Set `NO_COLOR=1` to disable color.
Diagnostics go to stderr. Lookup and input failures produce no partial count.
Scripts should check the exit status before reading JSON.

## Proposed extension for review

Direct encoding selection is currently unsupported. To let callers pin the
encoding independently of model names, add these paths together in a follow-up.

```text
tiktoken count [-m MODEL | -e ENCODING] [-o plain|json] [-t TEXT | [--] FILE]
tiktoken get encodings [-o name|json]
```

- Apply the current model default and warn only when both selectors are absent.
  Reject an explicit model plus encoding with exit 2 in either order.
- Accept `-e` or `--encoding` with the six canonical names above. Reject an
  unknown encoding before reading input. Keep the mapping in the engine adapter.
- Add the resolved `encoding` field to count JSON and model catalog JSON.
  An explicit encoding sets `model` and all capacity fields to null.
  Plain output stays unchanged.
- List canonical encodings in sorted order, one per line or as a JSON string
  array. Keep model aliases separate from canonical encodings.
