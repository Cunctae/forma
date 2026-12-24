//! Reads token files in the Design Tokens format, version 2025.10, into typed values.
//!
//! Token files are untrusted input. Every limit below exists so that a hostile
//! file produces an error instead of exhausting memory or time.
#![forbid(unsafe_code)]

use serde_json::{Map, Value as Json};
use std::collections::BTreeMap;

const MAX_TOKENS: usize = 20_000;
const MAX_PATH: usize = 200;
const MAX_REFERENCE_STEPS: usize = 32;
const MAX_FONTS: usize = 20;
const MAX_FONT_NAME: usize = 100;
const MAX_NUMBER: f64 = 1e9;

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub path: Vec<String>,
    pub value: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Color(Color),
    Dimension(Dimension),
    FontFamily(Vec<String>),
    FontWeight(f64),
    /// Seconds.
    Duration(f64),
    CubicBezier([f64; 4]),
    Number(f64),
    Shadow(Shadow),
}

impl Value {
    /// The name of this type in a token file.
    pub fn kind(&self) -> &'static str {
        match self {
            Value::Color(_) => "color",
            Value::Dimension(_) => "dimension",
            Value::FontFamily(_) => "fontFamily",
            Value::FontWeight(_) => "fontWeight",
            Value::Duration(_) => "duration",
            Value::CubicBezier(_) => "cubicBezier",
            Value::Number(_) => "number",
            Value::Shadow(_) => "shadow",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub space: ColorSpace,
    pub components: [f64; 3],
    pub alpha: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dimension {
    pub value: f64,
    pub unit: Unit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub color: Color,
    pub x: Dimension,
    pub y: Dimension,
    pub blur: Dimension,
    pub spread: Dimension,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorSpace {
    Srgb,
    DisplayP3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Unit {
    Px,
    Rem,
}

/// A token as written in the file, before references are followed.
struct Raw<'a> {
    own_type: Option<&'a str>,
    group_type: Option<&'a str>,
    value: &'a Json,
}

/// Parses, validates and resolves token files, given as pairs of file name and text.
/// References may cross files. On failure, lists every problem found.
pub fn load(files: &[(&str, &str)]) -> Result<Vec<Token>, Vec<String>> {
    // serde_json stops at 128 nested levels, which also bounds the recursion in `walk`.
    // ponytail: a repeated JSON key silently keeps the last value; needs a custom
    // deserializer if that turns out to hide real mistakes.
    let mut parsed = Vec::new();
    let mut errors = Vec::new();
    for (name, text) in files {
        match serde_json::from_str(text) {
            Ok(Json::Object(root)) => parsed.push(root),
            Ok(_) => errors.push(format!("{name}: must contain a JSON object")),
            Err(e) => errors.push(format!("{name}: invalid JSON: {e}")),
        }
    }
    let mut raw = BTreeMap::new();
    for root in &parsed {
        walk(root, "", None, &mut raw, &mut errors);
    }
    // Many references to one large value would otherwise multiply it in memory.
    if raw.len() > MAX_TOKENS {
        return Err(vec![format!("a design system may have up to {MAX_TOKENS} tokens")]);
    }

    let mut tokens = Vec::new();
    for (path, token) in &raw {
        match resolve(&raw, token).and_then(|(kind, value)| parse(&raw, kind, value)) {
            Ok(value) => tokens.push(Token { path: path.split('.').map(String::from).collect(), value }),
            Err(e) => errors.push(format!("{path}: {e}")),
        }
    }
    if errors.is_empty() { Ok(tokens) } else { Err(errors) }
}

/// Names end up as identifiers in generated code, so only plain characters are allowed.
// ponytail: ASCII only, although the format allows any Unicode. Widening this needs
// identifier rules for each target language.
pub fn is_valid_name(name: &str) -> bool {
    name.chars().any(|c| c.is_ascii_alphanumeric())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_'))
}

fn walk<'a>(
    object: &'a Map<String, Json>,
    path: &str,
    group_type: Option<&'a str>,
    raw: &mut BTreeMap<String, Raw<'a>>,
    errors: &mut Vec<String>,
) {
    let place = if path.is_empty() { "top level" } else { path };
    let is_root = path.is_empty();
    for key in object.keys().filter(|k| k.starts_with('$')) {
        let known = match key.as_str() {
            "$type" | "$description" | "$extensions" | "$deprecated" => true,
            "$value" => !is_root,
            "$schema" => is_root,
            _ => false,
        };
        if !known {
            errors.push(format!("{place}: {} is not supported", short(key)));
        }
    }
    let own_type = match object.get("$type") {
        Some(Json::String(kind)) => Some(kind.as_str()),
        Some(_) => {
            errors.push(format!("{place}: $type must be text"));
            None
        }
        None => None,
    };

    let mut children = object.iter().filter(|(k, _)| !k.starts_with('$'));
    if let (Some(value), false) = (object.get("$value"), is_root) {
        if children.next().is_some() {
            errors.push(format!("{place}: a token cannot contain other tokens"));
        }
        let token = Raw { own_type, group_type, value };
        if raw.insert(path.to_string(), token).is_some() {
            errors.push(format!("{place}: defined more than once"));
        }
        return;
    }

    for (name, child) in children {
        if !is_valid_name(name) {
            errors.push(format!(
                "{place}: the name {} may only use the letters A to Z, digits, spaces, '-' and '_'",
                short(name)
            ));
        } else if path.len() + name.len() >= MAX_PATH {
            errors.push(format!("{place}: a token path may have up to {MAX_PATH} characters"));
        } else {
            let child_path = if is_root { name.clone() } else { format!("{path}.{name}") };
            match child {
                Json::Object(child) => walk(child, &child_path, own_type.or(group_type), raw, errors),
                _ => errors.push(format!("{child_path}: expected a token or a group")),
            }
        }
    }
}

fn alias(value: &Json) -> Option<&str> {
    value.as_str()?.strip_prefix('{')?.strip_suffix('}')
}

/// Follows references until it reaches a value, and returns that value with its type.
fn resolve<'a>(raw: &BTreeMap<String, Raw<'a>>, start: &Raw<'a>) -> Result<(&'a str, &'a Json), String> {
    let mut token = start;
    let mut seen = Vec::new();
    while let Some(target) = alias(token.value) {
        if seen.contains(&target) {
            return Err(format!("circular reference through {}", short(target)));
        }
        if seen.len() == MAX_REFERENCE_STEPS {
            return Err(format!("more than {MAX_REFERENCE_STEPS} references in a row"));
        }
        seen.push(target);
        token = raw.get(target).ok_or_else(|| format!("there is no token named {}", short(target)))?;
    }
    let kind = token.own_type.or(token.group_type).ok_or("no $type on the token or its groups")?;
    match start.own_type {
        Some(own) if own != kind => {
            Err(format!("has type {} but refers to a token of type {}", short(own), short(kind)))
        }
        _ => Ok((kind, token.value)),
    }
}

fn parse<'a>(raw: &BTreeMap<String, Raw<'a>>, kind: &str, value: &'a Json) -> Result<Value, String> {
    match kind {
        "color" => Ok(Value::Color(parse_color(value)?)),
        "shadow" => parse_shadow(raw, value),
        "dimension" => Ok(Value::Dimension(parse_dimension(value)?)),
        "duration" => {
            let (value, unit) = parse_measure(value)?;
            if value < 0.0 {
                return Err("a duration cannot be negative".into());
            }
            match unit {
                "ms" => Ok(Value::Duration(value / 1000.0)),
                "s" => Ok(Value::Duration(value)),
                other => Err(format!("unit must be ms or s, not {}", short(other))),
            }
        }
        "fontFamily" => parse_fonts(value),
        "fontWeight" => parse_weight(value),
        "cubicBezier" => {
            let [x1, y1, x2, y2] = numbers(value)?;
            if !(0.0..=1.0).contains(&x1) || !(0.0..=1.0).contains(&x2) {
                return Err("the first and third numbers must be between 0 and 1".into());
            }
            Ok(Value::CubicBezier([x1, y1, x2, y2]))
        }
        "number" => Ok(Value::Number(number(value)?)),
        _ => Err(format!("type {} is not supported", short(kind))),
    }
}

fn parse_dimension(value: &Json) -> Result<Dimension, String> {
    let (value, unit) = parse_measure(value)?;
    let unit = match unit {
        "px" => Unit::Px,
        "rem" => Unit::Rem,
        other => return Err(format!("unit must be px or rem, not {}", short(other))),
    };
    Ok(Dimension { value, unit })
}

/// Returns the value itself, or what it refers to if it is a reference.
fn follow<'a>(raw: &BTreeMap<String, Raw<'a>>, kind: &'static str, value: &'a Json) -> Result<&'a Json, String> {
    let start = Raw { own_type: Some(kind), group_type: None, value };
    resolve(raw, &start).map(|(_, value)| value)
}

/// Each part of a shadow is a value of its own or a reference to a token.
fn parse_shadow<'a>(raw: &BTreeMap<String, Raw<'a>>, value: &'a Json) -> Result<Value, String> {
    let names = ["color", "offsetX", "offsetY", "blur", "spread", "inset"];
    let fields = fields(value, &names)?;
    if fields.get("inset").is_some_and(|v| v != false) {
        return Err("inset shadows are not supported".into());
    }
    let part = |name: &str, kind: &'static str| {
        let value = fields.get(name).ok_or_else(|| format!("a shadow needs {name}"))?;
        follow(raw, kind, value)
    };
    let size = |name| parse_dimension(part(name, "dimension")?);
    Ok(Value::Shadow(Shadow {
        color: parse_color(part("color", "color")?)?,
        x: size("offsetX")?,
        y: size("offsetY")?,
        blur: size("blur")?,
        spread: size("spread")?,
    }))
}

fn parse_color(value: &Json) -> Result<Color, String> {
    let fields = fields(value, &["colorSpace", "components", "alpha", "hex"])?;
    let space = match fields.get("colorSpace").and_then(Json::as_str) {
        Some("srgb") => ColorSpace::Srgb,
        Some("display-p3") => ColorSpace::DisplayP3,
        Some(other) => {
            return Err(format!("color space {} is not supported, use srgb or display-p3", short(other)));
        }
        None => return Err("a color needs a colorSpace".into()),
    };
    let components = numbers(fields.get("components").unwrap_or(&Json::Null))?;
    let alpha = fields.get("alpha").map_or(Ok(1.0), number)?;
    if components.iter().chain([&alpha]).any(|n| !(0.0..=1.0).contains(n)) {
        return Err("color components and alpha must be between 0 and 1".into());
    }
    if let Some(hex) = fields.get("hex") {
        let digits = hex.as_str().and_then(|h| h.strip_prefix('#'));
        if !digits.is_some_and(|d| d.len() == 6 && d.bytes().all(|b| b.is_ascii_hexdigit())) {
            return Err("hex must look like #1a2b3c".into());
        }
    }
    Ok(Color { space, components, alpha })
}

fn parse_fonts(value: &Json) -> Result<Value, String> {
    let names = match value {
        Json::Array(names) => names.as_slice(),
        single => std::slice::from_ref(single),
    };
    if names.is_empty() || names.len() > MAX_FONTS {
        return Err(format!("expected 1 to {MAX_FONTS} font names"));
    }
    let names = names.iter().map(|name| match name.as_str() {
        Some(name) if !name.is_empty() && name.len() <= MAX_FONT_NAME => Ok(name.to_string()),
        _ => Err(format!("a font name must be text of 1 to {MAX_FONT_NAME} bytes")),
    });
    Ok(Value::FontFamily(names.collect::<Result<_, _>>()?))
}

fn parse_weight(value: &Json) -> Result<Value, String> {
    let weight = match value.as_str() {
        None => number(value)?,
        Some("thin" | "hairline") => 100.0,
        Some("extra-light" | "ultra-light") => 200.0,
        Some("light") => 300.0,
        Some("normal" | "regular" | "book") => 400.0,
        Some("medium") => 500.0,
        Some("semi-bold" | "demi-bold") => 600.0,
        Some("bold") => 700.0,
        Some("extra-bold" | "ultra-bold") => 800.0,
        Some("black" | "heavy") => 900.0,
        Some("extra-black" | "ultra-black") => 950.0,
        Some(other) => return Err(format!("unknown font weight {}", short(other))),
    };
    if !(1.0..=1000.0).contains(&weight) {
        return Err("a font weight must be between 1 and 1000".into());
    }
    Ok(Value::FontWeight(weight))
}

fn parse_measure(value: &Json) -> Result<(f64, &str), String> {
    let fields = fields(value, &["value", "unit"])?;
    let unit = fields.get("unit").and_then(Json::as_str);
    Ok((number(fields.get("value").unwrap_or(&Json::Null))?, unit.ok_or("expected a unit")?))
}

/// Reads an object and rejects properties that are not in `allowed`.
pub fn fields<'a>(value: &'a Json, allowed: &[&str]) -> Result<&'a Map<String, Json>, String> {
    let fields = value
        .as_object()
        .ok_or_else(|| format!("expected an object with {}, or a {{reference}}", allowed.join(", ")))?;
    match fields.keys().find(|key| !allowed.contains(&key.as_str())) {
        Some(key) => Err(format!("unknown property {}", short(key))),
        None => Ok(fields),
    }
}

fn numbers<const N: usize>(value: &Json) -> Result<[f64; N], String> {
    let list = value.as_array().filter(|list| list.len() == N);
    let list = list.ok_or_else(|| format!("expected a list of {N} numbers"))?;
    let mut result = [0.0; N];
    for (slot, item) in result.iter_mut().zip(list) {
        *slot = number(item)?;
    }
    Ok(result)
}

fn number(value: &Json) -> Result<f64, String> {
    match value.as_f64() {
        Some(n) if n.abs() <= MAX_NUMBER => Ok(n),
        Some(_) => Err(format!("numbers may not go beyond {MAX_NUMBER}")),
        None => Err("expected a number".into()),
    }
}

/// Quotes text from the file for an error message: no control characters, bounded length.
pub fn short(text: &str) -> String {
    let mut start: String = text.chars().take(40).collect();
    if start.len() < text.len() {
        start.push('…');
    }
    format!("{start:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn errors(text: &str) -> String {
        load(&[("file", text)]).expect_err("should be rejected").join("\n")
    }

    /// Wraps a value in a one-token file.
    fn one(kind: &str, value: &str) -> Result<Value, Vec<String>> {
        let text = format!(r#"{{"t": {{"$type": "{kind}", "$value": {value}}}}}"#);
        load(&[("file", &text)]).map(|mut tokens| tokens.remove(0).value)
    }

    #[test]
    fn reads_every_supported_type() {
        assert_eq!(
            one("color", r##"{"colorSpace": "srgb", "components": [1, 0.5, 0], "hex": "#ff8000"}"##),
            Ok(Value::Color(Color { space: ColorSpace::Srgb, components: [1.0, 0.5, 0.0], alpha: 1.0 }))
        );
        assert_eq!(
            one("dimension", r#"{"value": 0.5, "unit": "rem"}"#),
            Ok(Value::Dimension(Dimension { value: 0.5, unit: Unit::Rem }))
        );
        assert_eq!(one("duration", r#"{"value": 200, "unit": "ms"}"#), Ok(Value::Duration(0.2)));
        assert_eq!(one("fontFamily", r#""Inter""#), Ok(Value::FontFamily(vec!["Inter".into()])));
        assert_eq!(one("fontWeight", r#""bold""#), Ok(Value::FontWeight(700.0)));
        assert_eq!(one("cubicBezier", "[0.5, -1, 1, 2]"), Ok(Value::CubicBezier([0.5, -1.0, 1.0, 2.0])));
        assert_eq!(one("number", "2.3"), Ok(Value::Number(2.3)));
    }

    #[test]
    fn follows_references_and_inherits_types() {
        let base = r#"{"base": {"$type": "number", "one": {"$value": 1}}}"#;
        let links = r#"{
            "brand": {"$value": "{base.one}"},
            "size": {"$type": "dimension", "link": {"$value": "{brand}"}}
        }"#;
        let tokens = load(&[("links", links), ("base", base)]).unwrap();
        assert_eq!(tokens.len(), 3);
        assert!(tokens.iter().all(|t| t.value == Value::Number(1.0)));
        assert_eq!(tokens[0].path, ["base", "one"]);
    }

    #[test]
    fn rejects_bad_values() {
        for (kind, value) in [
            ("color", r#"{"colorSpace": "srgb", "components": [2, 0, 0]}"#),
            ("color", r#"{"colorSpace": "srgb", "components": [0, 0]}"#),
            ("color", r#"{"colorSpace": "oklch", "components": [0, 0, 0]}"#),
            ("color", r#"{"colorSpace": "srgb", "components": [0, 0, 0], "alhpa": 0}"#),
            ("color", r#"{"colorSpace": "srgb", "components": [0, 0, 0], "hex": "red"}"#),
            ("dimension", r#"{"value": 1, "unit": "em"}"#),
            ("duration", r#"{"value": -1, "unit": "s"}"#),
            ("dimension", r#"{"value": 1}"#),
            ("dimension", r#""12px""#),
            ("fontWeight", "0"),
            ("fontWeight", r#""Bold""#),
            ("fontFamily", "[]"),
            ("cubicBezier", "[2, 0, 0, 0]"),
            ("number", "1e10"),
            ("number", r#""1""#),
            ("shadow", "{}"),
            ("gradient", "[]"),
        ] {
            assert!(one(kind, value).is_err(), "accepted {kind} {value}");
        }
    }

    #[test]
    fn shadows_may_refer_to_other_tokens() {
        let text = |color| {
            format!(
                r#"{{
                "ink": {{"$type": "color", "$value": {{"colorSpace": "srgb", "components": [0, 0, 0]}}}},
                "four": {{"$type": "dimension", "$value": {{"value": 4, "unit": "px"}}}},
                "zero": {{"$type": "dimension", "$value": {{"value": 0, "unit": "px"}}}},
                "hover": {{"$type": "shadow", "$value": {{"color": "{{{color}}}", "offsetX": "{{four}}",
                    "offsetY": "{{four}}", "blur": "{{zero}}", "spread": "{{zero}}"}}}}
            }}"#
            )
        };
        let tokens = load(&[("file", &text("ink"))]).unwrap();
        let shadow = tokens.iter().find_map(|t| match t.value {
            Value::Shadow(shadow) => Some(shadow),
            _ => None,
        });
        assert_eq!(shadow.unwrap().x.value, 4.0);
        assert!(errors(&text("four")).contains("refers to a token of type"));
        assert!(errors(&text("nope")).contains("no token named"));
    }

    #[test]
    fn a_token_defined_in_two_files_is_an_error() {
        let text = r#"{"a": {"$type": "number", "$value": 1}}"#;
        let result = load(&[("one", text), ("two", text)]);
        assert!(result.unwrap_err()[0].contains("more than once"));
    }

    #[test]
    fn rejects_bad_structure() {
        assert!(errors("[]").contains("JSON object"));
        assert!(errors("{").contains("invalid JSON"));
        assert!(errors(r#"{"a": {"$value": 1}}"#).contains("no $type"));
        assert!(errors(r#"{"a": 1}"#).contains("expected a token or a group"));
        assert!(errors(r#"{"a": {"$extends": "{b}"}}"#).contains("not supported"));
        assert!(errors(r#"{"a": {"$type": "number", "$value": 1, "b": {}}}"#).contains("cannot contain"));
        assert!(
            errors(r#"{"a": {"$type": "number", "$value": 1}, "b": {"$type": "color", "$value": "{a}"}}"#)
                .contains("refers to a token of type")
        );
    }

    #[test]
    fn reports_every_problem_at_once() {
        let text = r#"{"$type": "number", "a": {"$value": "x"}, "b": {"$value": "{nope}"}}"#;
        assert_eq!(load(&[("file", text)]).unwrap_err().len(), 2);
    }

    #[test]
    fn rejects_circular_and_endless_references() {
        let circular = r#"{"a": {"$value": "{b}"}, "b": {"$value": "{a}"}}"#;
        assert!(errors(circular).contains("circular"));

        let mut chain = String::from(r#"{"t0": {"$type": "number", "$value": 1}"#);
        for i in 1..=MAX_REFERENCE_STEPS + 1 {
            chain += &format!(r#", "t{i}": {{"$value": "{{t{}}}"}}"#, i - 1);
        }
        assert!(errors(&(chain + "}")).contains("references in a row"));
    }

    #[test]
    fn rejects_names_that_could_become_code() {
        for name in ["a;b", "a}b", "a.b", "*/", "a\\nb", "é", " ", "", "a\\u202eb"] {
            let text = format!(r#"{{"{name}": {{"$type": "number", "$value": 1}}}}"#);
            assert!(errors(&text).contains("may only use"), "accepted {name:?}");
        }
    }

    #[test]
    fn hostile_sizes_stay_bounded() {
        let deep = r#"{"a":"#.repeat(50_000);
        assert!(errors(&deep).contains("recursion limit"));

        let long = "x".repeat(1_000_000);
        assert!(errors(&format!(r#"{{"{long}": {{}}}}"#)).len() < 200);
        assert!(errors(&format!(r#"{{"a": {{"$value": "{{{long}}}"}}}}"#)).len() < 200);
        assert!(one("fontFamily", &format!(r#""{long}""#)).is_err());
    }

    #[test]
    fn rejects_too_many_tokens() {
        let mut text = String::from(r#"{"$type": "number", "t": {"$value": 1}"#);
        for i in 0..MAX_TOKENS {
            text += &format!(r#", "t{i}": {{"$value": "{{t}}"}}"#);
        }
        assert!(errors(&(text + "}")).contains("up to 20000 tokens"));
    }

    #[test]
    fn messages_do_not_carry_control_characters() {
        let text = r#"{"\u001b[2J": {}, "a": {"$type": "\u001b[2J", "$value": 1}}"#;
        assert!(!errors(text).contains('\u{1b}'));
    }
}
