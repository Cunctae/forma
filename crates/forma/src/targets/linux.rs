//! C source files for GTK 4: functions that create native widgets, and their stylesheet.

use super::web::fonts;
use super::{MARKER, Output, Result, bytes, dropped, fixed_rem, points_of, svg_steps, tidy, token_names, type_name};
use crate::names::{pascal, snake};
use crate::system::{Component, Icon, System};
use cunctae_tessera::{Color, ColorSpace, Value};
use kurbo::PathEl;

const RUNTIME: &str = include_str!("linux.c");

pub fn build(system: &System) -> Result<Output> {
    let names = token_names(&system.tokens, |path| snake(path).to_ascii_uppercase())?;
    let prefix = snake(&[&system.name]);
    let upper = prefix.to_ascii_uppercase();
    let mut notes = fixed_rem(&system.tokens, "pixels");

    let mut header = format!("/* {MARKER} */\n#pragma once\n\n#include <gtk/gtk.h>\n\nG_BEGIN_DECLS\n\n");
    for (token, name) in system.tokens.iter().zip(&names) {
        header += &format!("#define {upper}_{name} {}\n", constant(&token.value));
        if matches!(&token.value, Value::Color(c) if c.space != ColorSpace::Srgb) {
            notes.push(format!("{}: display-p3 was read as sRGB", token.path.join(".")));
        }
    }
    let mut code = format!("/* {MARKER} */\n#include \"{prefix}.h\"\n\n{RUNTIME}");
    if !system.icons.is_empty() {
        let list: Vec<_> = system
            .icons
            .iter()
            .map(|i| format!("    {upper}_ICON_NAME_{}", snake(&[&i.name]).to_uppercase()))
            .collect();
        header += &format!("\ntypedef enum {{\n{}\n}} {}IconName;\n", list.join(",\n"), pascal(&[&system.name]));
        code += &icons(&system.icons);
    }
    let mut css = String::new();
    for component in &system.components {
        if component.role.name == "checkbox" {
            // The width sets the size of the square.
            notes.extend(dropped(component, &["height"]));
        }
        let (declaration, definition) = self::component(system, component);
        header += &declaration;
        code += &definition;
        css += &rules(system, component);
    }
    header += "\nG_END_DECLS\n";
    // Only `"` and `\` need care here, and the stylesheet has them only around font names.
    let lines = css.lines().map(|line| format!("    \"{}\\n\"\n", line.replace('\\', "\\\\").replace('"', "\\\"")));
    code += &format!("\nstatic const char css[] =\n    \"\"\n{};\n", lines.collect::<String>());
    Ok(Output { files: vec![(format!("{prefix}.h"), header), (format!("{prefix}.c"), code)], notes })
}

/// Returns the declaration and the definition of the function that creates a component.
fn component(system: &System, component: &Component) -> (String, String) {
    let class = format!("{}-{}", system.name, component.name);
    let function = format!("{}_new", snake(&[&system.name, &component.name]));
    let (mut enums, mut params, mut choices) = (String::new(), Vec::new(), String::new());
    for (i, option) in component.options.iter().enumerate() {
        let kind = type_name(system, component, Some(i));
        let label = format!("option_{}", snake(&[&option.name]));
        let start = snake(&[&system.name, &component.name, &option.name]).to_uppercase();
        let values: Vec<_> =
            option.values.iter().map(|v| format!("    {start}_{}", snake(&[v]).to_uppercase())).collect();
        enums += &format!("\ntypedef enum {{\n{}\n}} {kind};\n", values.join(",\n"));
        let classes: Vec<_> = option.values.iter().map(|v| format!("\"{}--{v}\"", option.name)).collect();
        choices += &format!(
            "    static const char *const {label}_classes[] = {{{}}};\n    \
             forma_choose(widget, {label}_classes, {}, {label});\n",
            classes.join(", "),
            classes.len()
        );
        params.push(format!("{kind} {label}"));
    }

    let base = &component.rules[0].style;
    // Without a size in the stylesheet, an icon keeps its own.
    let own = |property: &str| if base.iter().any(|(p, _)| *p == property) { "FALSE" } else { "TRUE" };
    let (before, label, create, after): (&[&str], &str, String, &str) = match component.role.name {
        "button" => (&["const char *label"], "NULL", "gtk_button_new_with_label(label)".into(), ""),
        "text" => (&["const char *text"], "NULL", format!("forma_text(text, {})", heading(component)), ""),
        "icon" => (
            &["ICON icon", "const char *label"],
            "label",
            format!(
                "forma_icon(&icons[(guint)icon < G_N_ELEMENTS(icons) ? icon : 0], label, {}, {})",
                own("width"),
                own("height")
            ),
            "",
        ),
        "avatar" => (&["GtkWidget *child", "const char *label"], "label", "forma_avatar(child)".into(), ""),
        "card" => (&[], "NULL", "gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0)".into(), ""),
        "input" => (
            &["const char *label", "const char *placeholder"],
            "label",
            "gtk_entry_new()".into(),
            "    gtk_entry_set_placeholder_text(GTK_ENTRY(widget), placeholder);\n",
        ),
        "checkbox" => (&["const char *label"], "NULL", "gtk_check_button_new_with_label(label)".into(), ""),
        "slider" => (
            &["const char *label", "double min", "double max", "double step"],
            "label",
            "gtk_scale_new_with_range(GTK_ORIENTATION_HORIZONTAL, min, max, step)".into(),
            "",
        ),
        "progress" => (&["const char *label"], "label", "gtk_progress_bar_new()".into(), ""),
        _ => (&["GtkOrientation orientation"], "NULL", "gtk_separator_new(orientation)".into(), ""),
    };
    let icon = format!("{}IconName", pascal(&[&system.name]));
    let mut all: Vec<String> = before.iter().map(|p| p.replace("ICON", &icon)).collect();
    all.extend(params);
    let signature = format!("GtkWidget *{function}({})", if all.is_empty() { "void".into() } else { all.join(", ") });
    let definition = format!(
        "\n{signature}\n{{\n    GtkWidget *widget = forma_new({create}, \"{class}\", {label});\n{after}{choices}    return widget;\n}}\n"
    );
    (format!("{enums}\n{signature};\n"), definition)
}

/// A C expression for the heading level, where the later rule wins.
fn heading(component: &Component) -> String {
    let mut level = String::from("0");
    for rule in &component.rules {
        let conditions: Vec<_> = (rule.options.iter())
            .map(|&(option, value)| format!("option_{} == {value}", snake(&[&component.options[option].name])))
            .collect();
        if let Some(n) = rule.heading {
            level = if conditions.is_empty() {
                n.to_string()
            } else {
                format!("({}) ? {n} : {level}", conditions.join(" && "))
            };
        }
    }
    level
}

fn icons(icons: &[Icon]) -> String {
    let mut text = String::new();
    let mut table = String::from("\nstatic const FormaIcon icons[] = {\n");
    for (i, icon) in icons.iter().enumerate() {
        text += &format!("\nstatic void forma_icon_{i}(cairo_t *cr)\n{{\n");
        for (step, numbers) in svg_steps(&icon.path) {
            let numbers: Vec<_> = numbers.iter().map(|n| tidy(*n).to_string()).collect();
            let call = match step {
                PathEl::MoveTo(_) => "move_to",
                PathEl::LineTo(_) => "line_to",
                PathEl::CurveTo(..) | PathEl::QuadTo(..) => "curve_to",
                PathEl::ClosePath => "close_path",
            };
            text += &format!("    cairo_{call}(cr{});\n", numbers.iter().map(|n| format!(", {n}")).collect::<String>());
        }
        text += "}\n";
        let rule = if icon.even_odd { "EVEN_ODD" } else { "WINDING" };
        table += &format!("    {{{}, {}, CAIRO_FILL_RULE_{rule}, forma_icon_{i}}},\n", icon.width, icon.height);
    }
    text + &table + "};\n"
}

/// The parts of a native widget that a role styles, as the end of a CSS selector.
fn rules(system: &System, component: &Component) -> String {
    let class = format!(".{}-{}", system.name, component.name);
    // GTK has no hover on disabled widgets, so the states need no further conditions.
    let selectors = super::web::selectors(component, &class, |state| match state {
        "hovered" => ":hover",
        "pressed" => ":active",
        "focused" => ":focus-within",
        "checked" => ":checked",
        _ => ":disabled",
    });
    let mut css = match component.role.name {
        "button" => format!(
            "{class} {{ background-image: none; box-shadow: none; text-shadow: none; min-height: 0; min-width: 0; }}\n{class}:focus-visible {{ outline: 2px solid currentColor; outline-offset: 2px; }}\n"
        ),
        "input" => format!("{class} {{ box-shadow: none; min-height: 0; }}\n"),
        "checkbox" => {
            format!("{class} > check {{ background-image: none; box-shadow: none; min-width: 0; min-height: 0; }}\n")
        }
        "slider" => format!(
            "{class} > trough, {class} > trough > highlight {{ border: none; border-radius: 999px; box-shadow: none; margin: 0; }}\n{class} > trough > slider {{ background-image: none; box-shadow: none; border: 2px solid currentColor; border-radius: 999px; margin: 0; min-width: 12px; min-height: 12px; }}\n"
        ),
        "progress" => format!(
            "{class} > trough, {class} > trough > progress {{ border: none; box-shadow: none; margin: 0; min-width: 0; }}\n"
        ),
        "separator" => format!("{class}.horizontal {{ min-width: 0; }}\n{class}.vertical {{ min-height: 0; }}\n"),
        _ => String::new(),
    };
    for (rule, selector) in component.rules.iter().zip(selectors) {
        // Each part of the widget collects the declarations that belong to it.
        let mut parts: Vec<(&str, String)> = Vec::new();
        for (property, token) in &rule.style {
            for (part, name) in places(component.role.name, property) {
                let value = value(&system.tokens[*token].value, name);
                let declaration = format!(" {name}: {value};");
                match parts.iter_mut().find(|(p, _)| p == part) {
                    Some((_, text)) => *text += &declaration,
                    None => parts.push((part, declaration)),
                }
            }
        }
        for (part, declarations) in parts {
            css += &format!("{selector}{part} {{{declarations} }}\n");
        }
    }
    css
}

/// Where a style goes: pairs of a part of the widget and a CSS property.
fn places(role: &str, property: &str) -> &'static [(&'static str, &'static str)] {
    match (role, property) {
        ("checkbox", "background") => &[(" > check", "background-color")],
        ("checkbox", "foreground") => &[(" > check", "color")],
        ("checkbox", "borderColor") => &[(" > check", "border-color")],
        ("checkbox", "borderWidth") => &[(" > check", "border-style"), (" > check", "border-width")],
        ("checkbox", "radius") => &[(" > check", "border-radius")],
        // The size of a GTK check does not include its border, and its mark needs room.
        ("checkbox", "width") => &[(" > check", "-gtk-icon-size")],
        ("checkbox", "height") => &[],
        ("slider", "background") => &[(" > trough", "background-color")],
        ("slider", "accent") => &[(" > trough > highlight", "background-color"), (" > trough > slider", "color")],
        ("slider", "foreground") => &[(" > trough > slider", "background-color")],
        ("slider", "height") => &[(" > trough", "min-height"), (" > trough > highlight", "min-height")],
        ("progress", "background") => &[(" > trough", "background-color")],
        ("progress", "accent") => &[(" > trough > progress", "background-color")],
        ("progress", "radius") => &[(" > trough", "border-radius"), (" > trough > progress", "border-radius")],
        ("progress", "height") => &[(" > trough", "min-height"), (" > trough > progress", "min-height")],
        ("separator", "borderColor") => &[("", "background-color")],
        ("separator", "borderWidth") => &[(".horizontal", "min-height"), (".vertical", "min-width")],
        (_, "gap") => &[("", "border-spacing")],
        (_, "background") => &[("", "background-color")],
        (_, "foreground") => &[("", "color")],
        (_, "borderColor") => &[("", "border-color")],
        (_, "borderWidth") => &[("", "border-style"), ("", "border-width")],
        (_, "radius") => &[("", "border-radius")],
        (_, "paddingX") => &[("", "padding-left"), ("", "padding-right")],
        (_, "paddingY") => &[("", "padding-top"), ("", "padding-bottom")],
        (_, "width") => &[("", "min-width")],
        (_, "height") => &[("", "min-height")],
        (_, "fontSize") => &[("", "font-size")],
        (_, "fontWeight") => &[("", "font-weight")],
        (_, "fontFamily") => &[("", "font-family")],
        (_, "shadow") => &[("", "box-shadow")],
        (_, "transition") => &[("", "transition-duration")],
        _ => &[],
    }
}

fn color(color: &Color) -> String {
    let [r, g, b, _] = bytes(color);
    if color.alpha == 1.0 { format!("#{r:02x}{g:02x}{b:02x}") } else { format!("rgba({r}, {g}, {b}, {})", color.alpha) }
}

fn value(value: &Value, property: &str) -> String {
    match value {
        _ if property == "border-style" => "solid".into(),
        // Leaves room for the border on each side.
        Value::Dimension(size) if property == "-gtk-icon-size" => format!("{}px", (points_of(size) * 0.8).round()),
        Value::Dimension(size) => format!("{}px", points_of(size)),
        Value::Color(c) => color(c),
        Value::Duration(seconds) => format!("{}s", tidy(*seconds)),
        Value::CubicBezier([x1, y1, x2, y2]) => format!("cubic-bezier({x1}, {y1}, {x2}, {y2})"),
        Value::FontWeight(n) | Value::Number(n) => n.to_string(),
        Value::FontFamily(names) => fonts(names),
        Value::Shadow(s) => {
            let sizes = [&s.x, &s.y, &s.blur, &s.spread].map(|size| format!("{}px", points_of(size)));
            format!("{} {}", sizes.join(" "), color(&s.color))
        }
    }
}

/// A token for C code. Sizes and times are plain numbers, everything else is CSS text.
fn constant(value: &Value) -> String {
    match value {
        Value::Dimension(size) => format!("({})", points_of(size)),
        Value::Duration(seconds) => format!("({})", tidy(*seconds)),
        Value::Number(n) | Value::FontWeight(n) => format!("({})", tidy(*n)),
        other => format!("\"{}\"", self::value(other, "").replace('\\', "\\\\").replace('"', "\\\"")),
    }
}
