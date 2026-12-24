//! Turns names from a definition into identifiers for each language.

/// Lowercase words joined by single hyphens, such as `arrow-left`.
pub fn is_kebab(name: &str) -> bool {
    name.len() <= 40
        && name != "self"
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .split('-')
            .all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

fn words<'a>(parts: &'a [&'a str]) -> impl Iterator<Item = &'a str> {
    parts.iter().flat_map(|part| part.split([' ', '-', '_'])).filter(|word| !word.is_empty())
}

/// `color.primary.600` becomes `ColorPrimary600`.
pub fn pascal(parts: &[&str]) -> String {
    let mut name = String::new();
    for word in words(parts) {
        let (first, rest) = word.split_at(1);
        // Keeps `1-5` and `15` apart, and never starts with a digit.
        if first.as_bytes()[0].is_ascii_digit() && (name.is_empty() || name.ends_with(|c: char| c.is_ascii_digit())) {
            name.push('_');
        }
        name += &first.to_ascii_uppercase();
        name += rest;
    }
    name
}

/// `color.primary.600` becomes `colorPrimary600`.
pub fn camel(parts: &[&str]) -> String {
    let name = pascal(parts);
    let (first, rest) = name.split_at(1);
    first.to_ascii_lowercase() + rest
}

/// Like `camel`, safe where Swift or Kotlin might read a keyword.
pub fn quoted_camel(parts: &[&str]) -> String {
    quoted(&camel(parts))
}

pub fn quoted(name: &str) -> String {
    // Every keyword is a single lowercase word, and backticks are always allowed.
    if name.bytes().all(|b| b.is_ascii_lowercase()) { format!("`{name}`") } else { name.into() }
}

/// `color.primary.600` becomes `color_primary_600`.
pub fn snake(parts: &[&str]) -> String {
    let name = words(parts).collect::<Vec<_>>().join("_");
    let name = name.to_ascii_lowercase();
    if name.starts_with(|c: char| c.is_ascii_digit()) { format!("_{name}") } else { name }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_are_valid_in_every_language() {
        assert_eq!(camel(&["font size", "Body-12"]), "fontSizeBody12");
        assert_eq!(pascal(&["space", "1-5"]), "Space1_5");
        assert_eq!(camel(&["600"]), "_600");
        assert_eq!(quoted_camel(&["default"]), "`default`");
        assert_eq!(snake(&["color", "Primary-600"]), "color_primary_600");
        assert_eq!(snake(&["600"]), "_600");
    }

    #[test]
    fn kebab_names_are_strict() {
        for name in ["a", "arrow-left", "p16", "x-2"] {
            assert!(is_kebab(name), "{name}");
        }
        for name in ["", "A", "a_b", "a--b", "-a", "a-", "1a", "self", "a b", "é"] {
            assert!(!is_kebab(name), "{name}");
        }
    }
}
