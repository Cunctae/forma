//! C# source with WinUI 3 controls, and a resource dictionary with the tokens for XAML.

use super::{
    MARKER, Output, Result, Syntax, bytes, dropped, escape, fixed_rem, float, points_of, statements, svg, tidy,
    token_names, type_name,
};
use crate::names::pascal;
use crate::system::{Component, System};
use cunctae_tessera::{Color, ColorSpace, Value};

const RUNTIME: &str = include_str!("windows.runtime.cs");

const USING: &str = "#nullable enable

using System;
using System.Linq;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Markup;
using Microsoft.UI.Xaml.Media;
using Windows.UI;
using Windows.UI.Text;
";

pub fn build(system: &System) -> Result<Output> {
    let names = token_names(&system.tokens, pascal)?;
    let prefix = pascal(&[&system.name]);
    let mut notes = fixed_rem(&system.tokens, "pixels");

    let mut xaml = format!(
        "<!-- {MARKER} -->\n<ResourceDictionary\n    xmlns=\"http://schemas.microsoft.com/winfx/2006/xaml/presentation\"\n    \
         xmlns:x=\"http://schemas.microsoft.com/winfx/2006/xaml\">\n"
    );
    let mut code = format!("// {MARKER}\n{USING}\nnamespace {prefix};\n\npublic static class {prefix}Tokens\n{{\n");
    for (token, name) in system.tokens.iter().zip(&names) {
        let (value, note) = value(&token.value);
        code += &format!("    public static readonly {} {name} = {value};\n", kind(&token.value));
        notes.extend(note.map(|note| format!("{}: {note}", token.path.join("."))));
        match &token.value {
            Value::Color(c) => {
                let [r, g, b, a] = bytes(c);
                xaml += &format!("    <Color x:Key=\"{prefix}{name}\">#{a:02X}{r:02X}{g:02X}{b:02X}</Color>\n");
            }
            Value::Dimension(size) => {
                xaml += &format!("    <x:Double x:Key=\"{prefix}{name}\">{}</x:Double>\n", points_of(size));
            }
            _ => {}
        }
    }
    code += &format!("}}\n\n{RUNTIME}");
    xaml += "</ResourceDictionary>\n";

    if !system.icons.is_empty() {
        let list: Vec<_> = system.icons.iter().map(|icon| pascal(&[&icon.name])).collect();
        code += &format!(
            "\npublic enum {prefix}IconName {{ {} }}\n\ninternal static class FormaIcons\n{{\n    \
             public static (double, double, string) Get({prefix}IconName icon) => icon switch\n    {{\n",
            list.join(", ")
        );
        for (icon, name) in system.icons.iter().zip(&list) {
            // F0 and F1 are the even-odd and the nonzero fill rule.
            let rule = if icon.even_odd { "F0" } else { "F1" };
            let (width, height) = (icon.width, icon.height);
            code +=
                &format!("        {prefix}IconName.{name} => ({width}, {height}, \"{rule} {}\"),\n", svg(&icon.path));
        }
        code += "        _ => (1, 1, \"\"),\n    };\n}\n";
    }
    for component in &system.components {
        let unsupported: &[&str] = match component.role.name {
            "button" | "input" => &["shadow", "transition"],
            "checkbox" => &["borderWidth", "width", "height"],
            "card" => &["foreground", "shadow"],
            _ => &[],
        };
        notes.extend(dropped(component, unsupported));
        if component.role.name == "button" && component.rules.iter().any(|rule| rule.state == Some("focused")) {
            notes.push(format!("{}: left out the state focused, which this platform draws itself", component.name));
        }
        code += &self::component(system, component, &names);
    }
    Ok(Output { files: vec![(format!("{prefix}.cs"), code), ("Tokens.xaml".into(), xaml)], notes })
}

const UNSUPPORTED: [&str; 2] = ["shadow", "transition"];

fn component(system: &System, component: &Component, tokens: &[String]) -> String {
    let name = type_name(system, component, None);
    let prefix = pascal(&[&system.name]);
    let (mut enums, mut members) = (String::new(), String::new());
    let mut property = |kind: &str, label: &str, default: &str| {
        members += &format!(
            "\n    public static readonly DependencyProperty {label}Property = DependencyProperty.Register(\n        \
             nameof({label}), typeof({}), typeof({name}), new PropertyMetadata({default}, (o, _) => (({name})o).Apply()));\n\n    \
             public {kind} {label}\n    {{\n        get => ({kind})GetValue({label}Property);\n        \
             set => SetValue({label}Property, value);\n    }}\n",
            kind.trim_end_matches('?')
        );
    };
    for (i, option) in component.options.iter().enumerate() {
        let kind = type_name(system, component, Some(i));
        let values: Vec<_> = option.values.iter().map(|v| pascal(&[v])).collect();
        enums += &format!("\npublic enum {kind} {{ {} }}\n", values.join(", "));
        property(&kind, &pascal(&[&option.name]), &format!("{kind}.{}", values[0]));
    }

    let (base, content, apply) = match component.role.name {
        "button" => ("Button", "", "Forma.ApplyButton(this, Styles)"),
        "input" => ("TextBox", "", "Forma.ApplyInput(this, Styles)"),
        "checkbox" => ("CheckBox", "", "Forma.ApplyCheckbox(this, Styles)"),
        "slider" => ("Slider", "", "Forma.ApplySlider(this, Styles)"),
        "progress" => ("ProgressBar", "", "Forma.ApplyProgress(this, Styles([]))"),
        "card" => ("StackPanel", "", "Forma.ApplyCard(this, Styles([]))"),
        "text" => {
            property("string", "Text", "\"\"");
            ("UserControl", "Text", "Content = Forma.Text(this, Text, Styles([]))")
        }
        "avatar" => {
            property("UIElement?", "Child", "null");
            property("string", "Label", "\"\"");
            // The old content has to let go of the child first.
            let apply = "if (Content is Border old) old.Child = null;\n        \
                         Forma.SetFont(this, Styles([]));\n        \
                         if (Forma.Brush(Styles([]).Foreground) is { } foreground) Foreground = foreground;\n        \
                         Content = Forma.Avatar(this, Child, Label, Styles([]))";
            ("UserControl", "Child", apply)
        }
        "icon" => {
            property(&format!("{prefix}IconName"), "Icon", &format!("default({prefix}IconName)"));
            property("string?", "Label", "null");
            ("UserControl", "", "Content = Forma.Icon(this, FormaIcons.Get(Icon), Label, Styles([]))")
        }
        _ => {
            property("Orientation", "Orientation", "Orientation.Horizontal");
            ("Grid", "", "Forma.ApplySeparator(this, Orientation, Styles([]))")
        }
    };
    let syntax = Syntax {
        wrap: ["if (", ") {"],
        option: &|component, option, value| {
            let kind = type_name(system, component, Some(option));
            let option = &component.options[option];
            format!("{} == {kind}.{}", pascal(&[&option.name]), pascal(&[&option.values[value]]))
        },
        state: &|state| format!("states.Contains(FormaState.{})", pascal(&[state])),
        assign: &|property, token| {
            if UNSUPPORTED.contains(&property) {
                format!("// {property} has no equivalent here")
            } else {
                format!("style.{} = {prefix}Tokens.{};", pascal(&[property]), tokens[token])
            }
        },
        heading: &|level| format!("style.Heading = {level};"),
    };
    let look = match base {
        "Button" | "TextBox" | "CheckBox" | "Slider" => format!("        Forma.UseCurrentLook(this, \"{base}\");\n"),
        _ => String::new(),
    };
    let attribute =
        if content.is_empty() { String::new() } else { format!("[ContentProperty(Name = nameof({content}))]\n") };
    format!(
        "{enums}\n{attribute}public partial class {name} : {base}\n{{\n    public {name}()\n    {{\n{look}        Apply();\n    }}\n{members}\n    \
         private void Apply()\n    {{\n        {apply};\n    }}\n\n    \
         private FormaStyle Styles(FormaState[] states)\n    {{\n        var style = new FormaStyle();\n{}        return style;\n    }}\n}}\n",
        statements(component, "        ", &syntax)
    )
}

fn color(color: &Color) -> String {
    let [r, g, b, a] = bytes(color);
    format!("Color.FromArgb({a}, {r}, {g}, {b})")
}

fn kind(value: &Value) -> &'static str {
    match value {
        Value::Color(_) | Value::Shadow(_) => "Color",
        Value::Dimension(_) | Value::Number(_) => "double",
        Value::Duration(_) => "TimeSpan",
        Value::CubicBezier(_) => "double[]",
        Value::FontWeight(_) => "FontWeight",
        Value::FontFamily(_) => "string",
    }
}

/// The value of a constant, and a note if it was changed.
fn value(value: &Value) -> (String, Option<String>) {
    let mut note = None;
    let code = match value {
        Value::Color(c) => {
            note = (c.space != ColorSpace::Srgb).then(|| "display-p3 was read as sRGB".into());
            color(c)
        }
        Value::Dimension(size) => points_of(size).to_string(),
        Value::Number(n) => tidy(*n).to_string(),
        Value::Duration(seconds) => format!("TimeSpan.FromSeconds({})", float(tidy(*seconds))),
        Value::CubicBezier(n) => format!("[{}]", n.map(float).join(", ")),
        Value::FontWeight(n) => format!("new({})", n.round()),
        // A comma separates fallback fonts.
        Value::FontFamily(names) => {
            let names = names.iter().map(|n| escape(n, |c| format!("\\U{c:08x}")));
            format!("\"{}\"", names.collect::<Vec<_>>().join(", "))
        }
        Value::Shadow(s) => {
            note = Some("only the color of a shadow was kept".into());
            color(&s.color)
        }
    };
    (code, note)
}
