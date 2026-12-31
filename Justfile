set positional-arguments
set dotenv-load := true

help:
    @just --list --unsorted

clean:
    cargo clean

build:
    cargo build
alias b := build

run *args:
    cargo run --features cli --bin tiktoken -- "$@"
alias r := run

release:
    cargo build --release

install:
    cargo install --path tiktoken-rs --features cli --bin tiktoken

test *args:
    cargo test --all-features {{args}}
alias t := test

bench *args:
    cargo +nightly bench {{args}}

# Bump version. level=major,minor,patch
version level:
    hk check --all
    git diff-index --exit-code HEAD > /dev/null || ! echo You have untracked changes. Commit your changes before bumping the version.
    cargo set-version --bump {{level}}
    cargo update # This bumps Cargo.lock
    VERSION=$(toml get tiktoken-rs/Cargo.toml package.version) && \
        git commit -am "Bump version {{level}} to $VERSION" && \
        git push origin HEAD
    git push

release-patch: build test
    just version patch

release-minor: build test
    just version minor

release-major: build test
    just version major
