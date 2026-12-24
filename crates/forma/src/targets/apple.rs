//! A Swift package with SwiftUI styles and views, for iOS 17 and macOS 14 or later.

use super::{
    MARKER, Output, Result, Syntax, dropped, escape, fixed_rem, points_of, statements, tidy, token_names, type_name,
};
use crate::names::{camel, pascal, quoted_camel};
use crate::system::{Component, Icon, System, points};
use cunctae_tessera::{Color, ColorSpace, Value};
use kurbo::PathEl;

const RUNTIME: &str = include_str!("apple.swift");

pub fn build(system: &System) -> Result<Output> {
    let names = token_names(&system.tokens, quoted_camel)?;
    let module = pascal(&[&system.name]);
    let mut notes = fixed_rem(&system.tokens, "points");

    let mut tokens = format!("// {MARKER}\nimport SwiftUI\n\npublic enum {module}Tokens {{\n");
    for (token, name) in system.tokens.iter().zip(&names) {
        let (value, note) = value(&token.value);
        tokens += &format!("    public static let {name}{value}\n");
        notes.extend(note.map(|note| format!("{}: {note}", token.path.join("."))));
    }
    tokens += "}\n";

    let mut code = format!("// {MARKER}\n{RUNTIME}");
    if !system.icons.is_empty() {
        code += &icons(&module, &system.icons);
    }
    for component in &system.components {
        code += &self::component(system, component, &names);
        if component.role.name == "slider" {
            notes.extend(dropped(component, &["background", "foreground", "height"]));
        }
    }
    let package = format!(
        "// swift-tools-version: 5.9\n// {MARKER}\nimport PackageDescription\n\nlet package = Package(\n    \
         name: \"{module}\",\n    platforms: [.iOS(.v17), .macOS(.v14)],\n    \
         products: [.library(name: \"{module}\", targets: [\"{module}\"])],\n    \
         targets: [.target(name: \"{module}\")]\n)\n"
    );
    let mut files = vec![("Package.swift".into(), package), (format!("Sources/{module}/Tokens.swift"), tokens)];
    // Shadow tokens use a type from the runtime, so it is always part of the package.
    files.push((format!("Sources/{module}/Components.swift"), code));
    Ok(Output { files, notes })
}

fn component(system: &System, component: &Component, tokens: &[String]) -> String {
    let name = type_name(system, component, None);
    let module = pascal(&[&system.name]);
    let (mut enums, mut stored, mut setup) = (String::new(), String::new(), String::new());
    let (mut params, mut args) = (Vec::new(), Vec::new());
    for (i, option) in component.options.iter().enumerate() {
        let kind = type_name(system, component, Some(i));
        let label = quoted_camel(&[&option.name]);
        let cases: Vec<_> = option.values.iter().map(|v| quoted_camel(&[v])).collect();
        enums += &format!("\npublic enum {kind}: CaseIterable, Sendable {{\n    case {}\n}}\n", cases.join(", "));
        stored += &format!("    private let {label}: {kind}\n");
        setup += &format!("        self.{label} = {label}\n");
        params.push(format!("{}: {kind} = .{}", camel(&[&option.name]), cases[0]));
        args.push(format!("{}: {label}", camel(&[&option.name])));
    }
    let args = args.join(", ");

    let syntax = Syntax {
        wrap: ["if ", " {"],
        option: &|component, option, value| {
            let option = &component.options[option];
            format!("{} == .{}", quoted_camel(&[&option.name]), quoted_camel(&[&option.values[value]]))
        },
        state: &|state| format!("states.contains(.{state})"),
        assign: &|property, token| format!("style.{property} = {module}Tokens.{}", tokens[token]),
        heading: &|level| format!("style.heading = .h{level}"),
    };
    let body = statements(component, "        ", &syntax);
    // Swift warns about a variable that nothing changes.
    let keyword = if body.contains(" style.") { "var" } else { "let" };
    let styles = format!(
        "    private func styles(_ states: Set<FormaState>) -> FormaStyle {{\n        \
         {keyword} style = FormaStyle()\n{body}        return style\n    }}\n"
    );

    // What the initializer takes before the options, what it stores, and the body.
    let call = camel(&[&system.name, &component.name]);
    let view = |generic: &str, fields: &str, before: &[&str], after: &[&str], setup_more: &str, body: &str| {
        let all: Vec<_> = (before.iter().map(|p| p.to_string()))
            .chain(params.clone())
            .chain(after.iter().map(|p| p.to_string()))
            .collect();
        format!(
            "\npublic struct {name}{generic}: View {{\n{stored}{fields}\n    public init({}) {{\n{setup}{setup_more}    \
             }}\n\n{styles}\n    public var body: some View {{\n{body}    }}\n}}\n",
            all.join(", ")
        )
    };
    let style = |protocol: &str, body: &str| {
        format!(
            "\npublic struct {name}Style: {protocol} {{\n{stored}\n    public init({}) {{\n{setup}    }}\n\n{styles}\n{body}}}\n",
            params.join(", ")
        )
    };
    let native_style = |protocol: &str, view: &str| {
        let body =
            format!("    public func makeBody(configuration: Configuration) -> some View {{\n        {view}\n    }}\n");
        format!(
            "{}\nextension {protocol} where Self == {name}Style {{\n    \
             public static func {call}({}) -> Self {{ Self({args}) }}\n}}\n",
            style(protocol, &body),
            params.join(", ")
        )
    };
    let modifier = |view: &str| {
        let body = format!("    public func body(content: Content) -> some View {{\n        {view}\n    }}\n");
        format!(
            "{}\nextension View {{\n    public func {call}({}) -> some View {{ modifier({name}Style({args})) }}\n}}\n",
            style("ViewModifier", &body),
            params.join(", ")
        )
    };

    let code = match component.role.name {
        "button" => native_style("ButtonStyle", "FormaButton(configuration: configuration, styles: styles)"),
        "checkbox" => native_style("ToggleStyle", "FormaCheckbox(configuration: configuration, styles: styles)"),
        "progress" => {
            native_style("ProgressViewStyle", "FormaProgress(configuration: configuration, style: styles([]))")
        }
        "input" => modifier("FormaInput(content: content, styles: styles)"),
        "slider" => modifier("FormaSlider(content: content, styles: styles)"),
        "text" => modifier(
            "let style = styles([])\n        \
             return content.modifier(FormaText(style: style)).modifier(FormaHeading(level: style.heading))",
        ),
        "card" => view(
            "<Content: View>",
            "    private let content: Content\n",
            &[],
            &["@ViewBuilder content: () -> Content"],
            "        self.content = content()\n",
            "        let style = styles([])\n        \
             HStack(spacing: style.gap) { content }\n            \
             .modifier(FormaText(style: style))\n            .modifier(FormaBox(style: style))\n",
        ),
        "avatar" => view(
            "<Content: View>",
            "    private let label: Text\n    private let content: Content\n",
            &["label: Text"],
            &["@ViewBuilder content: () -> Content"],
            "        self.label = label\n        self.content = content()\n",
            "        let style = styles([])\n        \
             content\n            .modifier(FormaText(style: style))\n            .modifier(FormaBox(style: style))\n            \
             .clipShape(FormaShape(radius: style.radius ?? 0))\n            \
             .accessibilityElement(children: .ignore)\n            .accessibilityLabel(label)\n            \
             .accessibilityAddTraits(.isImage)\n",
        ),
        "icon" => view(
            "",
            &format!("    private let icon: {module}IconName\n    private let label: Text?\n"),
            &[&format!("_ icon: {module}IconName"), "label: Text? = nil"],
            &[],
            "        self.icon = icon\n        self.label = label\n",
            "        let style = styles([])\n        \
             FormaIcon(size: icon.drawing.size, path: icon.drawing.path)\n            \
             .fill(style.foreground ?? .primary, style: FillStyle(eoFill: icon.drawing.evenOdd))\n            \
             .frame(width: style.width ?? icon.drawing.size.width, height: style.height ?? icon.drawing.size.height)\n            \
             .accessibilityLabel(label ?? Text(verbatim: \"\"))\n            .accessibilityAddTraits(.isImage)\n            \
             .accessibilityHidden(label == nil)\n",
        ),
        _ => view(
            "",
            "    private let axis: Axis\n",
            &["_ axis: Axis = .horizontal"],
            &[],
            "        self.axis = axis\n",
            "        let style = styles([])\n        let width = style.borderWidth ?? 1\n        \
             Rectangle()\n            .fill(style.borderColor ?? .primary)\n            \
             .frame(width: axis == .vertical ? width : nil, height: axis == .horizontal ? width : nil)\n            \
             .accessibilityHidden(true)\n",
        ),
    };
    enums + &code
}

fn icons(module: &str, icons: &[Icon]) -> String {
    let cases: Vec<_> = icons.iter().map(|icon| quoted_camel(&[&icon.name])).collect();
    let mut text = format!(
        "\nstruct FormaIcon: Shape {{\n    let size: CGSize\n    let path: Path\n\n    \
         func path(in rect: CGRect) -> Path {{\n        \
         path.applying(CGAffineTransform(scaleX: rect.width / size.width, y: rect.height / size.height))\n            \
         .offsetBy(dx: rect.minX, dy: rect.minY)\n    }}\n}}\n\n\
         public enum {module}IconName: CaseIterable, Sendable {{\n    case {}\n\n    \
         var drawing: (size: CGSize, evenOdd: Bool, path: Path) {{\n        var path = Path()\n        switch self {{\n",
        cases.join(", ")
    );
    for (icon, case) in icons.iter().zip(&cases) {
        text += &format!("        case .{case}:\n");
        for step in &icon.path {
            text += &format!("            path.{}\n", draw(step));
        }
        let (width, height) = (icon.width, icon.height);
        text += &format!("            return (CGSize(width: {width}, height: {height}), {}, path)\n", icon.even_odd);
    }
    text + "        }\n    }\n}\n"
}

fn draw(step: &PathEl) -> String {
    let numbers = points(step);
    let point = |i: usize| format!("CGPoint(x: {}, y: {})", tidy(numbers[i * 2]), tidy(numbers[i * 2 + 1]));
    match step {
        PathEl::MoveTo(_) => format!("move(to: {})", point(0)),
        PathEl::LineTo(_) => format!("addLine(to: {})", point(0)),
        PathEl::QuadTo(..) => format!("addQuadCurve(to: {}, control: {})", point(1), point(0)),
        PathEl::CurveTo(..) => {
            format!("addCurve(to: {}, control1: {}, control2: {})", point(2), point(0), point(1))
        }
        PathEl::ClosePath => "closeSubpath()".into(),
    }
}

fn color(color: &Color) -> String {
    let [r, g, b] = color.components;
    let space = match color.space {
        ColorSpace::Srgb => ".sRGB",
        ColorSpace::DisplayP3 => ".displayP3",
    };
    let opacity = if color.alpha == 1.0 { String::new() } else { format!(", opacity: {}", color.alpha) };
    format!("Color({space}, red: {r}, green: {g}, blue: {b}{opacity})")
}

/// The part of a constant after its name, and a note if the value was changed.
fn value(value: &Value) -> (String, Option<String>) {
    let code = match value {
        Value::Color(c) => format!(" = {}", color(c)),
        Value::Dimension(size) => format!(": CGFloat = {}", points_of(size)),
        Value::Duration(seconds) => format!(": TimeInterval = {}", tidy(*seconds)),
        Value::CubicBezier([x1, y1, x2, y2]) => format!(
            " = UnitCurve.bezier(startControlPoint: UnitPoint(x: {x1}, y: {y1}), endControlPoint: UnitPoint(x: {x2}, y: {y2}))"
        ),
        Value::Number(n) => format!(": Double = {n}"),
        Value::FontWeight(weight) => {
            const NAMES: [&str; 9] =
                ["ultraLight", "thin", "light", "regular", "medium", "semibold", "bold", "heavy", "black"];
            let step = (weight / 100.0).round().clamp(1.0, 9.0);
            let name = NAMES[step as usize - 1];
            let note =
                (step * 100.0 != *weight).then(|| format!("weight {weight} became the nearest SwiftUI weight, {name}"));
            return (format!(" = Font.Weight.{name}"), note);
        }
        Value::FontFamily(names) => {
            let names = names.iter().map(|n| format!("\"{}\"", escape(n, |c| format!("\\u{{{c:x}}}"))));
            format!(": [String] = [{}]", names.collect::<Vec<_>>().join(", "))
        }
        Value::Shadow(s) => format!(
            " = FormaShadow(color: {}, x: {}, y: {}, blur: {}, spread: {})",
            color(&s.color),
            points_of(&s.x),
            points_of(&s.y),
            points_of(&s.blur),
            points_of(&s.spread)
        ),
    };
    (code, None)
}
