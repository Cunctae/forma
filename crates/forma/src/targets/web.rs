//! CSS custom properties, and custom elements that wrap native HTML controls.

use super::{MARKER, Output, Result, bytes, escape, svg, tidy, token_names};
use crate::system::{Component, PROPERTIES, System};
use cunctae_tessera::{Color, ColorSpace, Dimension, Unit, Value};

const RUNTIME: &str = include_str!("web.js");

pub fn build(system: &System) -> Result<Output> {
    // Names keep their case because CSS is case-sensitive.
    let names = token_names(&system.tokens, |path| path.join("-").replace(' ', "-"))?;
    let mut css = format!("/* {MARKER} */\n:root {{\n");
    for (token, name) in system.tokens.iter().zip(&names) {
        css += &format!("  --{name}: {};\n", value(&token.value));
    }
    css += "}\n";

    let mut files = vec![(format!("{}.css", system.name), css)];
    if !system.components.is_empty() {
        let mut js = format!("// {MARKER}\n{{\n{RUNTIME}\nconst icons = {{\n");
        for icon in &system.icons {
            let rule = if icon.even_odd { "evenodd" } else { "nonzero" };
            let (width, height) = (icon.width, icon.height);
            js += &format!("  '{}': [{width}, {height}, '{rule}', '{}'],\n", icon.name, svg(&icon.path));
        }
        js += "};\n";
        for component in &system.components {
            js += &define(system, component, &names);
        }
        js += "}\n";
        files.push((format!("{}.js", system.name), js));
    }
    Ok(Output { files, notes: Vec::new() })
}

fn define(system: &System, component: &Component, tokens: &[String]) -> String {
    let options = component.options.iter().map(|option| {
        let values: Vec<_> = option.values.iter().map(|v| format!("'{v}'")).collect();
        format!("'{}': [{}]", option.name, values.join(", "))
    });
    let headings = component.rules.iter().filter_map(|rule| {
        let when = rule.options.iter().map(|&(option, value)| {
            let option = &component.options[option];
            format!("'{}': '{}'", option.name, option.values[value])
        });
        let when = when.collect::<Vec<_>>().join(", ");
        rule.heading.map(|level| format!("[{{ {when} }}, {level}]"))
    });
    format!(
        "\ndefine('{}-{}', Forma{}, {{ {} }}, [{}], `\n{}`);\n",
        system.name,
        component.name,
        crate::names::pascal(&[component.role.name]),
        options.collect::<Vec<_>>().join(", "),
        headings.collect::<Vec<_>>().join(", "),
        rules(component, tokens)
    )
}

fn rules(component: &Component, tokens: &[String]) -> String {
    // The base rule clears what it does not set, or a label inside a card would inherit the card's border.
    let base = &component.rules[0].style;
    let unset = PROPERTIES.iter().map(|(p, _)| p).filter(|p| !base.iter().any(|(b, _)| b == *p));
    let mut css = String::from("  .c {");
    unset.for_each(|property| css += &format!(" --_{property}: initial;"));
    css += " }\n";

    let selectors = selectors(component, ".c", |state| match state {
        "hovered" => ":hover:enabled",
        "pressed" => ":active:enabled",
        "focused" => ":focus-visible",
        other => {
            if other == "checked" {
                ":checked"
            } else {
                ":disabled"
            }
        }
    });
    for (rule, selector) in component.rules.iter().zip(selectors) {
        let style = rule.style.iter().map(|(p, token)| format!(" --_{p}: var(--{});", tokens[*token]));
        let style: String = style.collect();
        if !style.is_empty() {
            css += &format!("  {selector} {{{style} }}\n");
        }
    }
    css
}

/// One selector per rule. All get the same specificity, so that the later rule wins.
pub fn selectors(component: &Component, base: &str, state: fn(&str) -> &'static str) -> Vec<String> {
    let parts: Vec<String> = (component.rules.iter())
        .map(|rule| {
            let options = rule.options.iter().map(|&(option, value)| {
                let option = &component.options[option];
                format!(".{}--{}", option.name, option.values[value])
            });
            options.chain(rule.state.map(|s| state(s).to_string())).collect()
        })
        .collect();
    let weight = |part: &String| part.matches(['.', ':']).count();
    let most = parts.iter().map(weight).max().unwrap_or(0);
    (parts.iter()).map(|part| base.repeat(most - weight(part) + 1) + part).collect()
}

pub fn color(color: &Color) -> String {
    let [r, g, b, _] = bytes(color);
    let alpha = color.alpha;
    match color.space {
        ColorSpace::Srgb if alpha == 1.0 => format!("#{r:02x}{g:02x}{b:02x}"),
        ColorSpace::Srgb => format!("rgb({r} {g} {b} / {alpha})"),
        ColorSpace::DisplayP3 => {
            let [r, g, b] = color.components;
            format!("color(display-p3 {r} {g} {b} / {alpha})")
        }
    }
}

fn size(size: &Dimension) -> String {
    match size.unit {
        Unit::Px => format!("{}px", size.value),
        Unit::Rem => format!("{}rem", size.value),
    }
}

fn value(value: &Value) -> String {
    match value {
        Value::Color(c) => color(c),
        Value::Dimension(d) => size(d),
        Value::Duration(seconds) => format!("{}s", tidy(*seconds)),
        Value::CubicBezier([x1, y1, x2, y2]) => format!("cubic-bezier({x1}, {y1}, {x2}, {y2})"),
        Value::FontWeight(n) | Value::Number(n) => n.to_string(),
        Value::FontFamily(names) => fonts(names),
        Value::Shadow(s) => [size(&s.x), size(&s.y), size(&s.blur), size(&s.spread), color(&s.color)].join(" "),
    }
}

pub fn fonts(names: &[String]) -> String {
    let names = names.iter().map(|name| match name.as_str() {
        "serif" | "sans-serif" | "monospace" | "cursive" | "fantasy" | "system-ui" | "ui-serif" | "ui-sans-serif"
        | "ui-monospace" | "ui-rounded" => name.clone(),
        _ => format!("\"{}\"", escape(name, |c| format!("\\{c:x} "))),
    });
    names.collect::<Vec<_>>().join(", ")
}
