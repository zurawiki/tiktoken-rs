//! Shared model lookup for the library and model catalog consumers.

mod data;
mod estimate;

use std::{collections::HashMap, sync::LazyLock};

use crate::tokenizer::Tokenizer;
use data::{CONTEXT_PREFIXES, MODELS, TOKENIZER_PREFIXES};

struct Model {
    name: &'static str,
    tokenizer: Tokenizer,
    context: Option<usize>,
    snapshots: bool,
}

const fn exact(name: &'static str, tokenizer: Tokenizer, context: Option<usize>) -> Model {
    Model {
        name,
        tokenizer,
        context,
        snapshots: false,
    }
}

const fn release(name: &'static str, tokenizer: Tokenizer, context: usize) -> Model {
    Model {
        snapshots: true,
        ..exact(name, tokenizer, Some(context))
    }
}

static BY_NAME: LazyLock<HashMap<&str, &Model>> =
    LazyLock::new(|| MODELS.iter().map(|model| (model.name, model)).collect());

pub(crate) fn names() -> impl Iterator<Item = &'static str> {
    MODELS.iter().map(|model| model.name)
}

fn base_name(name: &str) -> &str {
    match name.strip_prefix("ft:") {
        Some(rest) => rest.split(':').next().unwrap_or_default(),
        None => name,
    }
}

// Only a trailing -YYYY-MM-DD inherits a release entry. A sibling such as
// -mini must be resolved independently because it may have a different window.
fn registered(name: &str) -> Option<&'static Model> {
    if let Some(model) = BY_NAME.get(name) {
        return Some(model);
    }
    BY_NAME
        .get(snapshot_base(name)?)
        .copied()
        .filter(|model| model.snapshots)
}

fn snapshot_base(name: &str) -> Option<&str> {
    let (base, date) = name.split_at_checked(name.len().checked_sub(11)?)?;
    if !date.bytes().enumerate().all(|(i, b)| match i {
        0 | 5 | 8 => b == b'-',
        _ => b.is_ascii_digit(),
    }) {
        return None;
    }
    Some(base)
}

fn longest_prefix<T: Copy>(name: &str, rules: &[(&str, T)]) -> Option<T> {
    rules
        .iter()
        .filter(|(prefix, _)| name.starts_with(prefix))
        .max_by_key(|(prefix, _)| prefix.len())
        .map(|(_, value)| *value)
}

pub(crate) fn estimated_from(name: &str) -> Option<&'static str> {
    let name = base_name(name);
    if registered(name).is_some() {
        return None;
    }
    estimate::previous(name).map(|model| model.name)
}

pub(crate) fn tokenizer(name: &str) -> Option<Tokenizer> {
    let name = base_name(name);
    registered(name)
        .or_else(|| estimate::previous(name))
        .map(|model| model.tokenizer)
        .or_else(|| longest_prefix(name, TOKENIZER_PREFIXES))
}

pub(crate) fn context(name: &str) -> Option<usize> {
    let name = base_name(name);
    if let Some(model) = registered(name).or_else(|| estimate::previous(name)) {
        return model
            .context
            .or_else(|| longest_prefix(model.name, CONTEXT_PREFIXES));
    }
    longest_prefix(name, CONTEXT_PREFIXES)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn keys_are_unique_and_nonempty() {
        fn check(keys: impl Iterator<Item = &'static str>) {
            let mut seen = HashSet::new();
            for key in keys {
                assert!(!key.is_empty() && key.trim() == key, "invalid key {key:?}");
                assert!(seen.insert(key), "duplicate key {key}");
            }
        }
        check(names());
        check(TOKENIZER_PREFIXES.iter().map(|row| row.0));
        check(CONTEXT_PREFIXES.iter().map(|row| row.0));
    }

    #[test]
    fn every_entry_resolves_for_direct_and_fine_tuned_names() {
        for model in MODELS {
            let mut names = vec![model.name.to_owned()];
            if model.snapshots {
                names.push(format!("{}-2026-01-01", model.name));
            }
            for name in names {
                for id in [name.clone(), format!("ft:{name}:org:id")] {
                    assert_eq!(tokenizer(&id), Some(model.tokenizer), "{id}");
                    assert_eq!(context(&id), context(model.name), "{id}");
                    if let Some(window) = model.context {
                        assert!(window > 0);
                        assert_eq!(context(&id), Some(window), "{id}");
                    }
                }
            }
        }
    }

    #[test]
    fn specific_rules_win_without_depending_on_table_order() {
        for rules in [[("gpt", 1), ("gpt-x", 2)], [("gpt-x", 2), ("gpt", 1)]] {
            assert_eq!(longest_prefix("gpt-x-mini", &rules), Some(2));
        }
        assert!(registered("gpt-4-turbo-mini").is_none());
        assert!(registered("gpt-4-turbo-2024-04-09").is_some());
        assert!(registered("davinci-002-2024-04-09").is_none());
        assert!(registered("🌍-2024-04-0").is_none());
    }
}
