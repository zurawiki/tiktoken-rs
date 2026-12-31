//! Infer an unlisted GPT release from an earlier release of the same variant.
//! No network lookup, model enumeration changes or copy of the context limits.

use super::{MODELS, Model, snapshot_base};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version(u8, u8);

fn number(s: &str) -> Option<u8> {
    if s.len() > 1 && s.starts_with('0') || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn parse(name: &str) -> Option<(Version, &str)> {
    let suffix = name.strip_prefix("gpt-")?;
    let (version, variant) = match suffix.split_once('-') {
        Some((_, "")) => return None,
        Some(pair) => pair,
        None => (suffix, ""),
    };
    let (major, minor) = version.split_once('.').unwrap_or((version, "0"));
    // Azure spells GPT-3.5 as gpt-35-turbo. It must not advance the generation limit.
    if major == "35" {
        return None;
    }
    Some((Version(number(major)?, number(minor)?), variant))
}

pub(super) fn previous(name: &str) -> Option<&'static Model> {
    let base = snapshot_base(name).unwrap_or(name);
    let (requested, variant) = parse(base)?;
    // Older GPT families use different encodings and their own compatibility rules.
    if requested < Version(5, 4) {
        return None;
    }

    let mut latest_major = 0;
    let mut best = None;
    for model in MODELS {
        let Some((version, candidate)) = parse(model.name) else {
            continue;
        };
        if version.0 < 5 {
            continue;
        }
        latest_major = latest_major.max(version.0);
        if candidate == variant
            && version <= requested
            && best.is_none_or(|(previous, _)| version > previous)
        {
            best = Some((version, model));
        }
    }
    // Allow the next generation, but don't extrapolate indefinitely.
    if requested.0 > latest_major.saturating_add(1) {
        return None;
    }
    best.map(|(_, model)| model)
}
