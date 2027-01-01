<!-- omit in toc -->
# Contributing to tiktoken-rs

First off, thanks for taking the time to contribute! ❤️

All types of contributions are encouraged and valued. See the [Table of Contents](#table-of-contents) for different ways to help and details about how this project handles them. Please make sure to read the relevant section before making your contribution. It will make it a lot easier for us maintainers and smooth out the experience for all involved. The community looks forward to your contributions. 🎉

> And if you like the project, but just don't have time to contribute, that's fine. There are other easy ways to support the project and show your appreciation, which we would also be very happy about:
>
> - Star the project
> - Tweet about it
> - Refer this project in your project's readme
> - Mention the project at local meetups and tell your friends/colleagues

<!-- omit in toc -->
## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [I Have a Question](#i-have-a-question)
- [I Want To Contribute](#i-want-to-contribute)
  - [Reporting Bugs](#reporting-bugs)
  - [Suggesting Enhancements](#suggesting-enhancements)
  - [Your First Code Contribution](#your-first-code-contribution)
  - [Improving The Documentation](#improving-the-documentation)
- [Styleguides](#styleguides)
  - [Commit Messages](#commit-messages)
- [Join The Project Team](#join-the-project-team)

## Code of Conduct

This project and everyone participating in it is governed by the
[tiktoken-rs Code of Conduct](https://github.com/zurawiki/tiktoken-rsblob/master/CODE_OF_CONDUCT.md).
By participating, you are expected to uphold this code. Please report unacceptable behavior
to <support@zura.wiki>.

## I Have a Question

> If you want to ask a question, we assume that you have read the available [Documentation](https://github.com/zurawiki/tiktoken-rs).

Before you ask a question, it is best to search for existing [Issues](https://github.com/zurawiki/tiktoken-rs/issues) that might help you. In case you have found a suitable issue and still need clarification, you can write your question in this issue. It is also advisable to search the internet for answers first.

If you then still feel the need to ask a question and need clarification, we recommend the following:

- Open an [Issue](https://github.com/zurawiki/tiktoken-rs/issues/new).
- Provide as much context as you can about what you're running into.
- Provide project and platform versions (nodejs, npm, etc), depending on what seems relevant.

We will then take care of the issue as soon as possible.

<!--
You might want to create a separate issue tag for questions and include it in this description. People should then tag their issues accordingly.

Depending on how large the project is, you may want to outsource the questioning, e.g. to Stack Overflow or Gitter. You may add additional contact and information possibilities:
- IRC
- Slack
- Gitter
- Stack Overflow tag
- Blog
- FAQ
- Roadmap
- E-Mail List
- Forum
-->

## I Want To Contribute

> ### Legal Notice <!-- omit in toc -->
>
> When contributing to this project, you must agree that you have authored 100% of the content, that you have the necessary rights to the content and that the content you contribute may be provided under the project license.

### Reporting Bugs

<!-- omit in toc -->
#### Before Submitting a Bug Report

A good bug report shouldn't leave others needing to chase you up for more information. Therefore, we ask you to investigate carefully, collect information and describe the issue in detail in your report. Please complete the following steps in advance to help us fix any potential bug as fast as possible.

- Make sure that you are using the latest version.
- Determine if your bug is really a bug and not an error on your side e.g. using incompatible environment components/versions (Make sure that you have read the [documentation](https://github.com/zurawiki/tiktoken-rs). If you are looking for support, you might want to check [this section](#i-have-a-question)).
- To see if other users have experienced (and potentially already solved) the same issue you are having, check if there is not already a bug report existing for your bug or error in the [bug tracker](https://github.com/zurawiki/tiktoken-rsissues?q=label%3Abug).
- Also make sure to search the internet (including Stack Overflow) to see if users outside of the GitHub community have discussed the issue.
- Collect information about the bug:
  - Stack trace (Traceback)
  - OS, Platform and Version (Windows, Linux, macOS, x86, ARM)
  - Version of the interpreter, compiler, SDK, runtime environment, package manager, depending on what seems relevant.
  - Possibly your input and the output
  - Can you reliably reproduce the issue? And can you also reproduce it with older versions?

<!-- omit in toc -->
#### How Do I Submit a Good Bug Report?

> You must never report security related issues, vulnerabilities or bugs including sensitive information to the issue tracker, or elsewhere in public. Instead sensitive bugs must be sent by email to <security@zura.wiki>.
<!-- You may add a PGP key to allow the messages to be sent encrypted as well. -->

We use GitHub issues to track bugs and errors. If you run into an issue with the project:

- Open an [Issue](https://github.com/zurawiki/tiktoken-rs/issues/new). (Since we can't be sure at this point whether it is a bug or not, we ask you not to talk about a bug yet and not to label the issue.)
- Explain the behavior you would expect and the actual behavior.
- Please provide as much context as possible and describe the *reproduction steps* that someone else can follow to recreate the issue on their own. This usually includes your code. For good bug reports you should isolate the problem and create a reduced test case.
- Provide the information you collected in the previous section.

Once it's filed:

- The project team will label the issue accordingly.
- A team member will try to reproduce the issue with your provided steps. If there are no reproduction steps or no obvious way to reproduce the issue, the team will ask you for those steps and mark the issue as `needs-repro`. Bugs with the `needs-repro` tag will not be addressed until they are reproduced.
- If the team is able to reproduce the issue, it will be marked `needs-fix`, as well as possibly other tags (such as `critical`), and the issue will be left to be [implemented by someone](#your-first-code-contribution).

<!-- You might want to create an issue template for bugs and errors that can be used as a guide and that defines the structure of the information to be included. If you do so, reference it here in the description. -->

### Suggesting Enhancements

This section guides you through submitting an enhancement suggestion for tiktoken-rs, **including completely new features and minor improvements to existing functionality**. Following these guidelines will help maintainers and the community to understand your suggestion and find related suggestions.

<!-- omit in toc -->
#### Before Submitting an Enhancement

- Make sure that you are using the latest version.
- Read the [documentation](https://github.com/zurawiki/tiktoken-rs) carefully and find out if the functionality is already covered, maybe by an individual configuration.
- Perform a [search](https://github.com/zurawiki/tiktoken-rs/issues) to see if the enhancement has already been suggested. If it has, add a comment to the existing issue instead of opening a new one.
- Find out whether your idea fits with the scope and aims of the project. It's up to you to make a strong case to convince the project's developers of the merits of this feature. Keep in mind that we want features that will be useful to the majority of our users and not just a small subset. If you're just targeting a minority of users, consider writing an add-on/plugin library.

<!-- omit in toc -->
#### How Do I Submit a Good Enhancement Suggestion?

Enhancement suggestions are tracked as [GitHub issues](https://github.com/zurawiki/tiktoken-rs/issues).

- Use a **clear and descriptive title** for the issue to identify the suggestion.
- Provide a **step-by-step description of the suggested enhancement** in as many details as possible.
- **Describe the current behavior** and **explain which behavior you expected to see instead** and why. At this point you can also tell which alternatives do not work for you.
- You may want to **include screenshots and animated GIFs** which help you demonstrate the steps or point out the part which the suggestion is related to. You can use [this tool](https://www.cockos.com/licecap/) to record GIFs on macOS and Windows, and [this tool](https://github.com/colinkeenan/silentcast) or [this tool](https://github.com/GNOME/byzanz) on Linux. <!-- this should only be included if the project has a GUI -->
- **Explain why this enhancement would be useful** to most tiktoken-rs users. You may also want to point out the other projects that solved it better and which could serve as inspiration.

<!-- You might want to create an issue template for enhancement suggestions that can be used as a guide and that defines the structure of the information to be included. If you do so, reference it here in the description. -->

### Your First Code Contribution

Install [rustup](https://rustup.rs/) and [mise](https://mise.jdx.dev/).
Activate mise in your shell and run these commands from the repository root
after reviewing the mise configuration.

```sh
git submodule update --init --recursive
rustup toolchain install stable --component llvm-tools-preview
rustup toolchain install nightly --profile minimal --component rustfmt,clippy
mise trust
mise install
```

### Rust toolchains

Rustup selects the compiler. Mise installs the developer utilities.

| Channel | Used for | Update policy |
| --- | --- | --- |
| `stable` | Default builds, CLI, tests, coverage and publishing | Follow stable with `rustup update stable` |
| `1.85.0` | Minimum supported compiler for the library and CLI | Change the manifest and Linux CI matrix together |
| `nightly` | hk formatting and Clippy, plus legacy `#[bench]` targets | Floating, selected explicitly with `+nightly` |

The test matrix sets `RUSTUP_TOOLCHAIN` so the minimum-version job overrides
`rust-toolchain.toml`. To reproduce that job locally, run
`CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo +1.85.0 test --all-features`
in a fresh checkout with that toolchain installed.

For everyday checks, run

```sh
hk check --all
cargo test --all-features
```

Use `hk fix --all` to apply Rust formatting and Clippy fixes. Git hook
installation is optional.

The [quality job](.github/workflows/ci.yml) lists the Cargo commands
for feature combinations, dependency checks, PR API comparisons and coverage.
Run `cargo llvm-cov nextest --all-features --html` to generate
`target/llvm-cov/html/index.html`. Doctests run separately in the regular test suite.

Run `PROPTEST_CASES=1024 cargo test --test properties` for additional Unicode,
ASCII and repeated-input cases. Commit any generated
`tiktoken-rs/tests/properties.regressions` file with the fix to replay failures.
Use `cargo build --profile profiling --features cli` for optimized binaries
with debug symbols.

### Improving The Documentation

Documentation lives in README.md and in the source code. Code documentation is handled by `rustdoc`, a tool that ships with the Rust toolchain. Find the documentation below:

<https://doc.rust-lang.org/rustdoc/what-is-rustdoc.html>

## Publishing tiktoken-rs

Before the first automated release, a maintainer should complete these steps.

1. Create the [GitHub environment](https://github.com/zurawiki/tiktoken-rs/settings/environments) named `crates-io`. Restrict deployments to the `main` branch and add required reviewers if desired.
2. In the [tiktoken-rs settings](https://crates.io/crates/tiktoken-rs/settings), add a GitHub trusted publisher for `zurawiki/tiktoken-rs` with workflow filename `ci.yml` and environment `crates-io`. The publish job runs in `ci.yml`. Only the GitHub release runs in `release.yml`.
3. Remove the old `CARGO_REGISTRY_TOKEN` GitHub secret and revoke its dedicated token on crates.io.

To release, bump the version in `tiktoken-rs/Cargo.toml` and merge to `main`.
For an unpublished version, CI runs a Cargo publish dry run and waits for tests
and lint to pass. The publish job uses a temporary crates.io token. After it
succeeds, GitHub creates the `v<version>` tag and release at the tested commit.

## Styleguides

### Commit Messages

Commit messages should follow "The Seven Rules of a great Git commit message" listed in <https://cbea.ms/git-commit/#seven-rules>

<!-- omit in toc -->
## Attribution

This guide is based on the **contributing-gen**. [Make your own](https://github.com/bttger/contributing-gen)!

## Updating model support

Edit [the catalog](tiktoken-rs/src/catalog/data.rs). Keep matching logic in
`catalog/mod.rs` and the vendored upstream sources unchanged for data updates.

1. Verify the model ID and **context window** in the [OpenAI model reference](https://developers.openai.com/api/docs/models).
   Check the encoding in [upstream tiktoken](https://github.com/openai/tiktoken/blob/main/tiktoken/model.py).
   Cite the source beside new families and identify local extensions.
2. Add one `release("model-id", O200kBase, 1_050_000)` row for a named model
   and its dated snapshots. Use the verified encoding and window for that ID.
   Use `exact` for aliases without snapshot inheritance. A `None` window
   delegates to the context prefix table and stays unknown if no rule matches.
3. Change prefix tables only for a documented family rule. Tokenizer and context
   prefixes are independent. The longest match wins. Check smaller variants and
   adjacent names so that a new rule cannot silently widen another model's window.
4. Run `cargo test --all-features`. Catalog tests cover registered names,
   snapshots, fine-tuned IDs and duplicate keys. Add an explicit regression case
   when a release changes a family default. CI compares against the pinned upstream
   model mappings. Run `git submodule update --init` to enable this check locally.
