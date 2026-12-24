//! A Rust module without dependencies. Each component is a function that returns styled text.

use super::{
    MARKER, Output, Result, Syntax, bytes, dropped, escape, float, points_of, statements, tidy, token_names, type_name,
};
use crate::names::{pascal, snake};
use crate::system::{Component, System};
use cunctae_tessera::{Color, ColorSpace, Value};

const RUNTIME: &str = include_str!("cli.runtime.rs");

pub fn build(system: &System) -> Result<Output> {
    let names = token_names(&system.tokens, |path| snake(path).to_ascii_uppercase())?;
    let prefix = pascal(&[&system.name]);
    let mut notes = Vec::new();

    let mut code = format!("// {MARKER}\n{RUNTIME}\npub mod tokens {{\n    use super::Rgb;\n");
    for (token, name) in system.tokens.iter().zip(&names) {
        let (value, note) = value(&token.value);
        code += &format!("    pub const {name}: {value};\n");
        notes.extend(note.map(|note| format!("{}: {note}", token.path.join("."))));
    }
    code += "}\n";

    if !system.icons.is_empty() {
        let names: Vec<_> = system.icons.iter().map(|icon| pascal(&[&icon.name])).collect();
        let list = |f: &dyn Fn(&String) -> String| names.iter().map(f).collect::<Vec<_>>().join(", ");
        code += &format!(
            "\n#[derive(Clone, Copy, Debug, PartialEq)]\npub enum {prefix}IconName {{ {} }}\n",
            list(&String::clone)
        );
        code += &format!(
            "\nimpl {prefix}IconName {{\n    pub const ALL: &[Self] = &[{}];\n\n    fn text(self) -> &'static str {{\n        match self {{\n",
            list(&|name| format!("Self::{name}"))
        );
        for (icon, name) in system.icons.iter().zip(&names) {
            code += &format!("            Self::{name} => \"{}\",\n", escape(&icon.text, |c| format!("\\u{{{c:x}}}")));
            if icon.text.is_empty() {
                notes.push(format!("icons.json: {} has no text, so it shows nothing", icon.name));
            }
        }
        code += "        }\n    }\n}\n";
    }
    for component in &system.components {
        let sizes = ["width", "height", "fontSize", "fontFamily", "shadow", "transition"];
        let more: &[&str] = match component.role.name {
            "checkbox" => &["radius", "borderWidth"],
            "slider" => &["foreground"],
            "avatar" => &["radius", "borderWidth", "borderColor"],
            "progress" => &["radius"],
            "separator" => &["borderWidth"],
            "card" => &["gap"],
            _ => &[],
        };
        notes.extend(dropped(component, &[&sizes, more].concat()));
        code += &self::component(system, component, &names);
    }
    Ok(Output { files: vec![(format!("{}.rs", snake(&[&system.name])), code)], notes })
}

/// The style properties that a terminal can show.
const SHOWN: [&str; 10] = [
    "background",
    "foreground",
    "borderColor",
    "accent",
    "borderWidth",
    "radius",
    "paddingX",
    "paddingY",
    "gap",
    "fontWeight",
];

fn component(system: &System, component: &Component, tokens: &[String]) -> String {
    let mut text = String::new();
    let (mut params, mut args) = (String::new(), String::new());
    for (i, option) in component.options.iter().enumerate() {
        let kind = type_name(system, component, Some(i));
        let label = format!("option_{}", snake(&[&option.name]));
        let values: Vec<_> = option.values.iter().map(|v| pascal(&[v])).collect();
        text += &format!(
            "\n#[derive(Clone, Copy, Debug, Default, PartialEq)]\npub enum {kind} {{\n    #[default]\n    {},\n}}\n",
            values.join(",\n    ")
        );
        params += &format!("{label}: {kind}, ");
        args += &format!(", {label}");
    }
    let syntax = Syntax {
        wrap: ["if ", " {"],
        option: &|component, option, value| {
            let kind = type_name(system, component, Some(option));
            let option = &component.options[option];
            format!("option_{} == {kind}::{}", snake(&[&option.name]), pascal(&[&option.values[value]]))
        },
        state: &|state| format!("states.contains(&State::{})", pascal(&[state])),
        assign: &|property, token| {
            if SHOWN.contains(&property) {
                format!("style.{} = Some(tokens::{});", field(property), tokens[token])
            } else {
                format!("// {property} has no equivalent here")
            }
        },
        heading: &|level| format!("style.heading = Some({level});"),
    };
    let name = snake(&[&system.name, &component.name]);
    text += &format!(
        "\n#[allow(unused_variables, unused_mut)]\nfn {name}_style(states: &[State]{}) -> Style {{\n    let mut style = Style::default();\n{}    style\n}}\n",
        params.split_terminator(", ").map(|p| format!(", {p}")).collect::<String>(),
        statements(component, "    ", &syntax)
    );
    let fixed = format!("&{name}_style(&[]{args}), colors");
    let styled = format!("&{name}_style(states{args}), colors");
    let icon = format!("icon: {}IconName, ", pascal(&[&system.name]));
    let (before, states, body) = match component.role.name {
        "button" => ("label: &str, ", "states: &[State], ", format!("button(label, {styled})")),
        "text" => ("content: &str, ", "", format!("text(content, {fixed})")),
        "icon" => (icon.as_str(), "", format!("text(icon.text(), {fixed})")),
        "avatar" => ("content: &str, ", "", format!("avatar(content, {fixed})")),
        "card" => ("content: &str, ", "", format!("card(content, {fixed})")),
        "input" => (
            "value: &str, placeholder: &str, width: usize, ",
            "states: &[State], ",
            format!("input(value, placeholder, width, {styled})"),
        ),
        "checkbox" => (
            "label: &str, ",
            "states: &[State], ",
            format!("checkbox(label, states.contains(&State::Checked), {styled})"),
        ),
        "slider" => ("part: f64, width: usize, ", "states: &[State], ", format!("slider(part, width, {styled})")),
        "progress" => ("part: Option<f64>, width: usize, ", "", format!("progress(part, width, {fixed})")),
        _ => ("vertical: bool, length: usize, ", "", format!("separator(vertical, length, {fixed})")),
    };
    text + &format!("\npub fn {name}({before}{params}{states}colors: Colors) -> String {{\n    {body}\n}}\n")
}

/// `borderColor` becomes `border_color`.
fn field(property: &str) -> String {
    property
        .chars()
        .map(|c| if c.is_ascii_uppercase() { format!("_{}", c.to_ascii_lowercase()) } else { c.into() })
        .collect()
}

fn color(color: &Color) -> String {
    let [r, g, b, _] = bytes(color);
    format!("Rgb({r}, {g}, {b})")
}

/// The type and value of a constant, and a note if the value was changed.
fn value(value: &Value) -> (String, Option<String>) {
    let mut note = None;
    let code = match value {
        Value::Color(c) => {
            if c.alpha != 1.0 {
                note = Some("transparency has no equivalent and was left out".into());
            } else if c.space != ColorSpace::Srgb {
                note = Some("display-p3 was read as sRGB".into());
            }
            format!("Rgb = {}", color(c))
        }
        Value::Dimension(size) => format!("f64 = {}", float(points_of(size))),
        Value::Duration(seconds) => {
            format!("std::time::Duration = std::time::Duration::from_micros({})", (seconds * 1e6).round())
        }
        Value::CubicBezier(n) => format!("[f64; 4] = [{}]", n.map(float).join(", ")),
        Value::Number(n) | Value::FontWeight(n) => format!("f64 = {}", float(tidy(*n))),
        Value::FontFamily(names) => {
            let names = names.iter().map(|n| format!("\"{}\"", escape(n, |c| format!("\\u{{{c:x}}}"))));
            format!("&[&str] = &[{}]", names.collect::<Vec<_>>().join(", "))
        }
        Value::Shadow(s) => {
            note = Some("only the color of a shadow was kept".into());
            format!("Rgb = {}", color(&s.color))
        }
    };
    (code, note)
}
