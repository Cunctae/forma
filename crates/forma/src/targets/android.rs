//! Kotlin source files with Jetpack Compose components, built on Material 3 and Foundation.

use super::{
    MARKER, Output, Result, Syntax, bytes, escape, float, points_of, statements, svg, tidy, token_names, type_name,
};
use crate::names::{camel, pascal, quoted, quoted_camel, snake};
use crate::system::{Component, System};
use cunctae_tessera::{Color, ColorSpace, Value};

const RUNTIME: &str = include_str!("android.kt");

pub fn build(system: &System) -> Result<Output> {
    let names = token_names(&system.tokens, pascal)?;
    let prefix = pascal(&[&system.name]);
    let package = snake(&[&system.name]);
    let header = format!("// {MARKER}\npackage {}\n", quoted(&package));

    let imports: Vec<&str> = RUNTIME.lines().filter(|line| line.starts_with("import ")).collect();
    let mut tokens =
        format!("{header}\n{}\nimport androidx.compose.ui.graphics.colorspace.ColorSpaces\n", imports.join("\n"));
    tokens += &format!("import kotlin.time.Duration.Companion.microseconds\n\nobject {prefix}Tokens {{\n");
    for (token, name) in system.tokens.iter().zip(&names) {
        tokens += &format!("    val {name} = {}\n", value(&token.value));
    }
    tokens += "}\n";

    let mut code = format!("{header}{RUNTIME}");
    if !system.icons.is_empty() {
        code += &format!("\nenum class {prefix}IconName {{\n");
        for icon in &system.icons {
            let fill = if icon.even_odd { "EvenOdd" } else { "NonZero" };
            code += &format!(
                "    {} {{ override val image by lazy {{ formaIcon(\"{}\", {}f, {}f, PathFillType.{fill}, \"{}\") }} }},\n",
                pascal(&[&icon.name]),
                icon.name,
                icon.width,
                icon.height,
                svg(&icon.path)
            );
        }
        code += "    ;\n\n    abstract val image: ImageVector\n}\n";
    }
    for component in &system.components {
        code += &self::component(system, component, &names);
    }
    let files = vec![(format!("{package}/Tokens.kt"), tokens), (format!("{package}/Components.kt"), code)];
    Ok(Output { files, notes: Vec::new() })
}

fn component(system: &System, component: &Component, tokens: &[String]) -> String {
    let name = type_name(system, component, None);
    let prefix = pascal(&[&system.name]);
    let mut text = String::new();
    let (mut params, mut defaults, mut args) = (String::new(), String::new(), String::new());
    for (i, option) in component.options.iter().enumerate() {
        let kind = type_name(system, component, Some(i));
        let label = quoted_camel(&[&option.name]);
        let values: Vec<_> = option.values.iter().map(|v| pascal(&[v])).collect();
        text += &format!("\nenum class {kind} {{ {} }}\n", values.join(", "));
        params += &format!(", {label}: {kind}");
        defaults += &format!("    {label}: {kind} = {kind}.{},\n", values[0]);
        args += &format!(", {label}");
    }

    let syntax = Syntax {
        wrap: ["if (", ") {"],
        option: &|component, option, value| {
            let kind = type_name(system, component, Some(option));
            let option = &component.options[option];
            format!("{} == {kind}.{}", quoted_camel(&[&option.name]), pascal(&[&option.values[value]]))
        },
        state: &|state| format!("FormaState.{} in states", pascal(&[state])),
        assign: &|property, token| format!("style.{property} = {prefix}Tokens.{}", tokens[token]),
        heading: &|level| format!("style.heading = {level}"),
    };
    let style = camel(&[&name, "style"]);
    text += &format!(
        "\nprivate fun {style}(states: Set<FormaState>{params}): FormaStyle {{\n    val style = FormaStyle()\n{}    return style\n}}\n",
        statements(component, "    ", &syntax)
    );
    let fixed = format!("{style}(emptySet(){args})");
    let styles = format!("{{ {style}(it{args}) }}");

    const MODIFIER: &str = "    modifier: Modifier = Modifier,\n";
    const ENABLED: &str = "    enabled: Boolean = true,\n";
    const ROW: &str = "    content: @Composable RowScope.() -> Unit,\n";
    let (before, after, body) = match component.role.name {
        "button" => (
            format!("    onClick: () -> Unit,\n{MODIFIER}{ENABLED}"),
            ROW,
            format!("FormaButton(onClick, modifier, enabled, {styles}, content)"),
        ),
        "text" => (format!("    text: String,\n{MODIFIER}"), "", format!("FormaText(text, modifier, {fixed})")),
        "icon" => (
            format!("    icon: {prefix}IconName,\n    label: String?,\n{MODIFIER}"),
            "",
            format!("FormaIcon(icon.image, label, modifier, {fixed})"),
        ),
        "avatar" => (
            format!("    label: String,\n{MODIFIER}"),
            "    content: @Composable () -> Unit,\n",
            format!("FormaAvatar(label, modifier, {fixed}, content)"),
        ),
        "card" => (MODIFIER.into(), ROW, format!("FormaCard(modifier, {fixed}, content)")),
        "input" => (
            format!(
                "    state: TextFieldState,\n    label: String,\n{MODIFIER}{ENABLED}    placeholder: String = \"\",\n    \
                 keyboardOptions: KeyboardOptions = KeyboardOptions.Default,\n    \
                 /** Hides what is typed, for passwords. */\n    secure: Boolean = false,\n"
            ),
            "",
            format!("FormaInput(state, label, modifier, enabled, placeholder, keyboardOptions, secure, {styles})"),
        ),
        "checkbox" => (
            format!("    checked: Boolean,\n    onCheckedChange: (Boolean) -> Unit,\n{MODIFIER}{ENABLED}"),
            ROW,
            format!("FormaCheckbox(checked, onCheckedChange, modifier, enabled, {styles}, content)"),
        ),
        "slider" => (
            format!(
                "    value: Float,\n    onValueChange: (Float) -> Unit,\n{MODIFIER}{ENABLED}    \
                 valueRange: ClosedFloatingPointRange<Float> = 0f..1f,\n    steps: Int = 0,\n"
            ),
            "",
            format!("FormaSlider(value, onValueChange, modifier, enabled, valueRange, steps, {styles})"),
        ),
        "progress" => (
            format!(
                "    /** From 0 to 1, or null when the end is not known. */\n    progress: (() -> Float)?,\n{MODIFIER}"
            ),
            "",
            format!("FormaProgress(progress, modifier, {fixed})"),
        ),
        _ => (
            format!("{MODIFIER}    vertical: Boolean = false,\n"),
            "",
            format!("FormaSeparator(vertical, modifier, {fixed})"),
        ),
    };
    text + &format!("\n@Composable\nfun {name}(\n{before}{defaults}{after}) {{\n    {body}\n}}\n")
}

fn color(color: &Color) -> String {
    match color.space {
        ColorSpace::Srgb => {
            let [r, g, b, a] = bytes(color);
            format!("Color(0x{a:02X}{r:02X}{g:02X}{b:02X})")
        }
        ColorSpace::DisplayP3 => {
            let [r, g, b] = color.components;
            format!("Color({r}f, {g}f, {b}f, {}f, ColorSpaces.DisplayP3)", color.alpha)
        }
    }
}

fn value(value: &Value) -> String {
    match value {
        Value::Color(c) => color(c),
        Value::Dimension(size) => format!("({}).dp", points_of(size)),
        Value::Duration(seconds) => format!("{}.microseconds", (seconds * 1e6).round()),
        Value::CubicBezier([x1, y1, x2, y2]) => format!("CubicBezierEasing({x1}f, {y1}f, {x2}f, {y2}f)"),
        Value::Number(n) => float(tidy(*n)),
        Value::FontWeight(n) => format!("FontWeight({})", n.round()),
        Value::FontFamily(names) => {
            let names = names.iter().map(|n| format!("\"{}\"", escape(n, |c| format!("${{Char({c})}}"))));
            format!("listOf({})", names.collect::<Vec<_>>().join(", "))
        }
        Value::Shadow(s) => format!(
            "FormaShadow({}, ({}).dp, ({}).dp, ({}).dp, ({}).dp)",
            color(&s.color),
            points_of(&s.x),
            points_of(&s.y),
            points_of(&s.blur),
            points_of(&s.spread)
        ),
    }
}
