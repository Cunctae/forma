//! Reads CSS custom properties into a token file.

use cunctae_tessera::is_valid_name;
use serde_json::{Map, Value as Json, json};
use std::collections::HashMap;

/// Returns the token file, and a note for each property that was left out.
pub fn css(css: &str) -> (Json, Vec<String>) {
    let css = without_comments(css);
    let mut tokens = Map::new();
    let mut notes = Vec::new();
    let mut seen = HashMap::new();

    // A declaration always follows '{', '}' or ';', so `.button--filled:hover` is not one.
    for statement in css.split(['{', '}', ';']) {
        let Some((name, value)) = statement
            .trim()
            .strip_prefix("--")
            .and_then(|s| s.split_once(':'))
        else {
            continue;
        };
        let (name, value) = (name.trim(), value.trim());
        // `escape_debug` keeps control characters from the file out of the terminal.
        let label = format!("--{}: {}", name.escape_debug(), value.escape_debug());
        if let Some(first) = seen.get(name) {
            if *first != value {
                notes.push(format!("{label} was skipped, the first value was kept"));
            }
            continue;
        }
        match token(value) {
            Some(token) if is_valid_name(name) => {
                seen.insert(name, value);
                tokens.insert(name.to_string(), token);
            }
            _ => notes.push(format!("{label} was skipped, it is not supported")),
        }
    }
    (Json::Object(tokens), notes)
}

fn without_comments(css: &str) -> String {
    let mut result = String::new();
    let mut rest = css;
    while let Some((before, after)) = rest.split_once("/*") {
        result += before;
        result.push(' ');
        rest = after.split_once("*/").map_or("", |(_, after)| after);
    }
    result + rest
}

fn token(value: &str) -> Option<Json> {
    if let Some(hex) = value.strip_prefix('#') {
        return color(hex);
    }
    let split = value
        .find(|c: char| c.is_ascii_alphabetic())
        .unwrap_or(value.len());
    let (number, unit) = value.split_at(split);
    let number: f64 = number.parse().ok()?;
    let number = if number.fract() == 0.0 {
        json!(number as i64)
    } else {
        json!(number)
    };
    let kind = match unit {
        "" => return Some(json!({"$type": "number", "$value": number})),
        "px" | "rem" => "dimension",
        "ms" | "s" => "duration",
        _ => return None,
    };
    Some(json!({"$type": kind, "$value": {"value": number, "unit": unit}}))
}

fn color(hex: &str) -> Option<Json> {
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let hex = match hex.len() {
        3 | 4 => hex.chars().flat_map(|c| [c, c]).collect(),
        6 | 8 => hex.to_ascii_lowercase(),
        _ => return None,
    };
    let channel = |i: usize| {
        let byte = u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or_default();
        (f64::from(byte) / 255.0 * 1e4).round() / 1e4
    };
    let mut value = json!({
        "colorSpace": "srgb",
        "components": [channel(0), channel(2), channel(4)],
        "hex": format!("#{}", &hex[..6]),
    });
    if hex.len() == 8 {
        value["alpha"] = json!(channel(6));
    }
    Some(json!({"$type": "color", "$value": value}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_only_declarations() {
        let (tokens, notes) = css(
            "/* --no: 1px; */ :root { --A-1: #FFF; --b:.5rem; --t: 200ms }
             .button--filled:hover { color: var(--A-1); --A-1: #000 }
             @media print { --c: calc(1px + 2px); --d: 1e3px; --A-1: #FFF }",
        );
        let names: Vec<_> = tokens.as_object().unwrap().keys().collect();
        assert_eq!(names, ["A-1", "b", "t"]);
        assert_eq!(notes.len(), 3, "{notes:?}");
        assert_eq!(cunctae_tessera::load(&tokens.to_string()).unwrap().len(), 3);
    }

    #[test]
    fn every_hex_color_survives_a_round_trip() {
        for byte in 0..=255u8 {
            let source = format!(":root {{ --c: #{byte:02x}{byte:02x}{byte:02x}; }}");
            let tokens = cunctae_tessera::load(&css(&source).0.to_string()).unwrap();
            let output = crate::targets::web(&tokens).unwrap().text;
            assert!(output.contains(&format!("#{byte:02x}{byte:02x}{byte:02x}")));
        }
    }

    #[test]
    fn hostile_css_does_not_panic() {
        for source in [
            "/*",
            "--",
            "--:",
            "{--a:#é}",
            "{--a:#ééé}",
            "{--é:1px}",
            "{--a:-}",
            "{--a:inf}",
        ] {
            assert_eq!(css(source).0, json!({}), "{source}");
        }
    }
}
