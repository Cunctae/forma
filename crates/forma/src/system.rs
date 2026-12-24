//! Loads a design system folder: its name, tokens, components and icons.

use crate::names::{is_kebab, pascal};
use cunctae_tessera::{Token, fields, short};
use kurbo::{Affine, BezPath, PathEl};
use serde_json::{Map, Value as Json};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

const MAX_FILE: u64 = 10 * 1024 * 1024;
const MAX_FILES: usize = 1000;
const MAX_LIST: usize = 200;
const MAX_PATH_STEPS: usize = 5000;

type Result<T> = std::result::Result<T, String>;

pub struct System {
    pub name: String,
    pub tokens: Vec<Token>,
    pub components: Vec<Component>,
    pub icons: Vec<Icon>,
}

pub struct Component {
    pub name: String,
    pub role: &'static Role,
    pub options: Vec<Choice>,
    /// The first rule is the base style and always applies.
    pub rules: Vec<Rule>,
}

/// An option of a component. The first value is the default.
pub struct Choice {
    pub name: String,
    pub values: Vec<String>,
}

#[derive(Default)]
pub struct Rule {
    /// Pairs of an index into `options` and an index into its `values`.
    pub options: Vec<(usize, usize)>,
    pub state: Option<&'static str>,
    /// Pairs of a property and an index into the tokens.
    pub style: Vec<(&'static str, usize)>,
    pub heading: Option<u8>,
}

pub struct Icon {
    pub name: String,
    pub width: f64,
    pub height: f64,
    pub even_odd: bool,
    pub path: Vec<PathEl>,
    /// Stands in for the icon on the command line.
    pub text: String,
}

/// What a component is. This selects the native control and what can be styled.
pub struct Role {
    pub name: &'static str,
    pub properties: &'static [&'static str],
    pub states: &'static [&'static str],
}

/// Every style property and the token type it takes.
pub const PROPERTIES: [(&str, &str); 16] = [
    ("background", "color"),
    ("foreground", "color"),
    ("borderColor", "color"),
    ("accent", "color"),
    ("borderWidth", "dimension"),
    ("radius", "dimension"),
    ("paddingX", "dimension"),
    ("paddingY", "dimension"),
    ("gap", "dimension"),
    ("width", "dimension"),
    ("height", "dimension"),
    ("fontSize", "dimension"),
    ("fontWeight", "fontWeight"),
    ("fontFamily", "fontFamily"),
    ("shadow", "shadow"),
    ("transition", "duration"),
];

#[rustfmt::skip]
pub const ROLES: [Role; 10] = [
    Role {
        name: "button",
        properties: &["background", "foreground", "borderColor", "borderWidth", "radius", "paddingX", "paddingY",
            "fontSize", "fontWeight", "fontFamily", "shadow", "transition"],
        states: &["hovered", "pressed", "focused", "disabled"],
    },
    Role {
        name: "text",
        properties: &["foreground", "fontSize", "fontWeight", "fontFamily"],
        states: &[],
    },
    Role { name: "icon", properties: &["foreground", "width", "height"], states: &[] },
    Role {
        name: "avatar",
        properties: &["background", "foreground", "borderColor", "borderWidth", "radius", "width", "height", "fontSize"],
        states: &[],
    },
    Role {
        name: "card",
        properties: &["background", "foreground", "borderColor", "borderWidth", "radius", "paddingX", "paddingY",
            "gap", "shadow"],
        states: &[],
    },
    Role {
        name: "input",
        properties: &["background", "foreground", "borderColor", "borderWidth", "radius", "paddingX", "paddingY",
            "fontSize", "fontWeight", "fontFamily", "shadow", "transition"],
        states: &["hovered", "focused", "disabled"],
    },
    Role {
        name: "checkbox",
        properties: &["background", "foreground", "borderColor", "borderWidth", "radius", "width", "height"],
        states: &["hovered", "checked", "disabled"],
    },
    Role {
        name: "slider",
        properties: &["background", "accent", "foreground", "height"],
        states: &["disabled"],
    },
    Role { name: "progress", properties: &["background", "accent", "radius", "height"], states: &[] },
    Role { name: "separator", properties: &["borderColor", "borderWidth"], states: &[] },
];

/// Option names that would clash with something every generated component already has.
const RESERVED_OPTIONS: [&str; 61] = [
    "action",
    "axis",
    "background",
    "checked",
    "child",
    "class",
    "content",
    "disabled",
    "enabled",
    "font-family",
    "font-size",
    "font-weight",
    "foreground",
    "height",
    "hidden",
    "icon",
    "id",
    "inout",
    "keyboard-options",
    "label",
    "language",
    "let",
    "margin",
    "max",
    "min",
    "modifier",
    "name",
    "on-checked-change",
    "on-click",
    "on-value-change",
    "opacity",
    "orientation",
    "padding",
    "part",
    "placeholder",
    "progress",
    "required",
    "resources",
    "role",
    "rotation",
    "scale",
    "secure",
    "shadow",
    "slot",
    "spacing",
    "state",
    "states",
    "step",
    "steps",
    "style",
    "tag",
    "text",
    "title",
    "transitions",
    "translation",
    "type",
    "value",
    "value-range",
    "var",
    "vertical",
    "width",
];

pub fn load(folder: &Path) -> std::result::Result<System, Vec<String>> {
    let root = folder.canonicalize().map_err(|e| vec![format!("cannot open {folder:?}: {e}")])?;
    let mut errors = Vec::new();

    let name = manifest(&root).unwrap_or_else(|e| {
        errors.push(format!("forma.json: {e}"));
        String::new()
    });

    let mut files = Vec::new();
    for path in list(&root, ".tokens.json", &mut errors) {
        match read(&root, &path) {
            Ok(text) => files.push((label(&path), text)),
            Err(e) => errors.push(format!("{}: {e}", label(&path))),
        }
    }
    let files: Vec<_> = files.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
    let tokens = cunctae_tessera::load(&files).unwrap_or_else(|e| {
        errors.extend(e);
        Vec::new()
    });
    // Without tokens, every reference in a component would be a second error.
    if !errors.is_empty() {
        return Err(errors);
    }

    let index: HashMap<String, usize> =
        (tokens.iter().enumerate()).map(|(i, token)| (token.path.join("."), i)).collect();
    let mut components = Vec::new();
    for path in list(&root.join("components"), ".json", &mut errors) {
        let name = label(&path).trim_end_matches(".json").to_string();
        let parsed = read(&root, &path).and_then(|text| component(&name, &text, &tokens, &index));
        match parsed {
            Ok(component) => components.push(component),
            Err(e) => errors.push(format!("components/{name}.json: {e}")),
        }
    }

    let mut icons = Vec::new();
    let path = root.join("icons.json");
    if path.exists() {
        match read(&root, &path).and_then(|text| parse_icons(&text)) {
            Ok(parsed) => icons = parsed,
            Err(e) => errors.push(format!("icons.json: {e}")),
        }
    }
    if icons.is_empty() && components.iter().any(|c| c.role.name == "icon") {
        errors.push("a component with the role icon needs icons in icons.json".into());
    }
    unique_types(&components, &mut errors);

    if errors.is_empty() { Ok(System { name, tokens, components, icons }) } else { Err(errors) }
}

/// Reads a file that must really be inside `root`, even when links are followed.
fn read(root: &Path, path: &Path) -> Result<String> {
    let real = path.canonicalize().map_err(|e| e.to_string())?;
    if !real.starts_with(root) {
        return Err("leads outside the design system folder".into());
    }
    read_text(&real)
}

pub fn read_text(path: &Path) -> Result<String> {
    let mut text = String::new();
    File::open(path)
        .and_then(|file| file.take(MAX_FILE + 1).read_to_string(&mut text))
        .map_err(|e| format!("cannot read the file: {e}"))?;
    if text.len() as u64 > MAX_FILE {
        return Err("the file is larger than 10 MB".into());
    }
    Ok(text)
}

/// Files in a folder with this ending, sorted. A missing folder counts as empty.
fn list(folder: &Path, ending: &str, errors: &mut Vec<String>) -> Vec<PathBuf> {
    let Ok(entries) = folder.read_dir() else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| label(path).ends_with(ending))
        .take(MAX_FILES + 1)
        .collect();
    if files.len() > MAX_FILES {
        errors.push(format!("a folder may have up to {MAX_FILES} files"));
    }
    files.sort();
    files
}

/// The file name, safe to print.
fn label(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    name.escape_debug().to_string()
}

fn manifest(root: &Path) -> Result<String> {
    let json = json(&read(root, &root.join("forma.json"))?)?;
    let name = fields(&json, &["name"])?.get("name").and_then(Json::as_str);
    match name {
        Some("forma") => Err("the name forma is taken by the generated code".into()),
        Some(name) if is_kebab(name) => Ok(name.into()),
        _ => Err("name must be lowercase words joined by hyphens".into()),
    }
}

fn json(text: &str) -> Result<Json> {
    serde_json::from_str(text).map_err(|e| format!("invalid JSON: {e}"))
}

fn kebab(name: &str) -> Result<String> {
    if is_kebab(name) {
        Ok(name.into())
    } else {
        Err(format!("the name {} must be lowercase words joined by hyphens, such as extra-large", short(name)))
    }
}

fn component(name: &str, text: &str, tokens: &[Token], index: &HashMap<String, usize>) -> Result<Component> {
    let name = kebab(name)?;
    let json = json(text)?;
    let known = ["role", "description", "options", "style", "heading", "rules"];
    let fields = fields(&json, &known)?;
    let role = fields.get("role").and_then(Json::as_str);
    let role = ROLES.iter().find(|r| Some(r.name) == role).ok_or_else(|| {
        let names: Vec<_> = ROLES.iter().map(|r| r.name).collect();
        format!("role must be one of: {}", names.join(", "))
    })?;

    let mut options = Vec::new();
    for (option, values) in object(fields.get("options"), "options")? {
        if RESERVED_OPTIONS.contains(&option.as_str()) {
            return Err(format!("{option} cannot be the name of an option"));
        }
        let values = values.as_array().filter(|v| !v.is_empty() && v.len() <= MAX_LIST);
        let values = values.ok_or_else(|| format!("{} needs a list of values", short(option)))?;
        let values = values.iter().map(|value| kebab(value.as_str().unwrap_or_default()));
        let values = values.collect::<Result<Vec<_>>>()?;
        if values.iter().map(|v| pascal(&[v])).collect::<HashSet<_>>().len() < values.len() {
            return Err(format!("{} has the same value twice", short(option)));
        }
        options.push(Choice { name: kebab(option)?, values });
    }

    let mut rules = vec![rule(fields, role, &options, tokens, index)?];
    let empty = Vec::new();
    let list = match fields.get("rules") {
        None => &empty,
        Some(Json::Array(list)) if list.len() <= MAX_LIST => list,
        Some(_) => return Err(format!("rules must be a list of up to {MAX_LIST} rules")),
    };
    for (i, item) in list.iter().enumerate() {
        let parsed = cunctae_tessera::fields(item, &["when", "style", "heading"])
            .and_then(|fields| rule(fields, role, &options, tokens, index));
        rules.push(parsed.map_err(|e| format!("rule {}: {e}", i + 1))?);
    }
    Ok(Component { name, role, options, rules })
}

fn object<'a>(value: Option<&'a Json>, name: &str) -> Result<Vec<(&'a String, &'a Json)>> {
    match value {
        None => Ok(Vec::new()),
        Some(Json::Object(map)) if map.len() <= MAX_LIST => Ok(map.iter().collect()),
        Some(_) => Err(format!("{name} must be an object")),
    }
}

fn rule(
    fields: &Map<String, Json>,
    role: &Role,
    options: &[Choice],
    tokens: &[Token],
    index: &HashMap<String, usize>,
) -> Result<Rule> {
    let mut rule = Rule::default();
    for (key, value) in object(fields.get("when"), "when")? {
        let value = value.as_str().unwrap_or_default();
        if key == "state" {
            let state = role
                .states
                .iter()
                .find(|s| **s == value)
                .ok_or_else(|| format!("the role {} has no state {}", role.name, short(value)))?;
            rule.state = Some(state);
        } else {
            let found = options
                .iter()
                .position(|o| o.name == *key)
                .and_then(|o| Some((o, options[o].values.iter().position(|v| v == value)?)));
            rule.options.push(
                found.ok_or_else(|| format!("there is no option {} with the value {}", short(key), short(value)))?,
            );
        }
    }

    for (key, value) in object(fields.get("style"), "style")? {
        let property = role
            .properties
            .iter()
            .find(|p| *p == key)
            .ok_or_else(|| format!("the role {} has no property {}", role.name, short(key)))?;
        let kind = PROPERTIES.iter().find(|(p, _)| p == property).map_or("", |p| p.1);
        let path = value.as_str().and_then(|v| v.strip_prefix('{')?.strip_suffix('}'));
        let path = path.ok_or_else(|| format!("{property} must refer to a token, such as {{name}}"))?;
        let token = *index.get(path).ok_or_else(|| format!("{property}: there is no token named {}", short(path)))?;
        let actual = tokens[token].value.kind();
        if actual != kind {
            return Err(format!("{property} needs a {kind} token, but {path} is a {actual}"));
        }
        rule.style.push((property, token));
    }

    if let Some(level) = fields.get("heading") {
        let level = level.as_u64().filter(|n| (1..=6).contains(n) && role.name == "text");
        rule.heading = Some(level.ok_or("heading must be 1 to 6, on the role text")? as u8);
    }
    Ok(rule)
}

/// Two components must not produce the same type name, such as `ButtonSize`.
fn unique_types(components: &[Component], errors: &mut Vec<String>) {
    let mut seen: HashSet<String> = ["Tokens", "IconName"].map(String::from).into();
    for component in components {
        let name = pascal(&[&component.name]);
        let options = component.options.iter().map(|o| pascal(&[&component.name, &o.name]));
        for name in options.chain([format!("{name}Style"), name.clone()]) {
            if !seen.insert(name.clone()) {
                errors.push(format!("two parts of the system would both be named {name}"));
            }
        }
    }
}

fn parse_icons(text: &str) -> Result<Vec<Icon>> {
    let json = json(text)?;
    let icons = json.as_object().ok_or("expected an object with icons")?;
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for (name, value) in icons {
        let icon = icon(name, value).map_err(|e| format!("{}: {e}", short(name)))?;
        if !seen.insert(pascal(&[name])) {
            return Err(format!("{name} is too similar to another icon name"));
        }
        result.push(icon);
    }
    Ok(result)
}

fn icon(name: &str, value: &Json) -> Result<Icon> {
    let fields = fields(value, &["viewBox", "path", "evenOdd", "text"])?;
    let view: Vec<f64> = (fields.get("viewBox").and_then(Json::as_array))
        .map(|list| list.iter().filter_map(Json::as_f64).collect())
        .unwrap_or_default();
    let [x, y, width, height] = view[..] else {
        return Err("viewBox must be a list of 4 numbers".into());
    };
    if view.iter().any(|n| n.abs() > 1e5) || width <= 0.0 || height <= 0.0 {
        return Err("viewBox is out of range".into());
    }

    let data = fields.get("path").and_then(Json::as_str).ok_or("path is missing")?;
    let mut path = BezPath::from_svg(data).map_err(|_| "path is not valid SVG path data")?;
    path.apply_affine(Affine::translate((-x, -y)));
    let path: Vec<PathEl> = path.iter().collect();
    if path.is_empty() || path.len() > MAX_PATH_STEPS {
        return Err(format!("path must have 1 to {MAX_PATH_STEPS} steps"));
    }
    if (path.iter().flat_map(points)).any(|n| !n.is_finite() || n.abs() > 1e6) {
        return Err("path has a number that is out of range".into());
    }

    let text = fields.get("text").map_or(Some(""), Json::as_str);
    let text = text.filter(|t| t.chars().count() <= 4 && !t.chars().any(char::is_control));
    Ok(Icon {
        name: kebab(name)?,
        width,
        height,
        even_odd: fields.get("evenOdd").is_some_and(|v| v == true),
        path,
        text: text.ok_or("text must be up to 4 printable characters")?.into(),
    })
}

/// The coordinates of one path step: x and y of each point, in order.
pub fn points(step: &PathEl) -> Vec<f64> {
    let points = match *step {
        PathEl::MoveTo(a) | PathEl::LineTo(a) => vec![a],
        PathEl::QuadTo(a, b) => vec![a, b],
        PathEl::CurveTo(a, b, c) => vec![a, b, c],
        PathEl::ClosePath => vec![],
    };
    points.iter().flat_map(|p| [p.x, p.y]).collect()
}
