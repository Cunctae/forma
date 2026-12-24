//! End to end tests: a folder goes in, and files or errors come out.

use crate::targets::TARGETS;
use crate::{MARKER, build, system, write};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/cunctum")
}

/// An empty folder for one test.
fn folder(test: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("forma-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(path.join("components")).unwrap();
    path
}

const TOKENS: &str = r##"{
    "ink": {"$type": "color", "$value": {"colorSpace": "srgb", "components": [0, 0, 0]}},
    "big": {"$type": "dimension", "$value": {"value": 1.5, "unit": "rem"}},
    "evil": {"$type": "fontFamily", "$value": ["x\"; } */ \\(exit(1)) ${y} `\n"]}
}"##;

/// Loads a design system with one component, and returns the errors.
fn errors_of(test: &str, component: &str) -> String {
    let path = folder(test);
    fs::write(path.join("forma.json"), r#"{"name": "demo"}"#).unwrap();
    fs::write(path.join("a.tokens.json"), TOKENS).unwrap();
    fs::write(path.join("components/part.json"), component).unwrap();
    match system::load(&path) {
        Ok(_) => String::new(),
        Err(errors) => errors.join("\n"),
    }
}

#[test]
fn cunctum_ui_builds_the_same_way_every_time() {
    let system = system::load(&example()).unwrap();
    assert_eq!((system.components.len(), system.icons.len()), (10, 4));
    for (name, target) in TARGETS {
        let (first, second) = (target(&system).unwrap(), target(&system).unwrap());
        assert_eq!(first.files, second.files, "{name}");
        for (path, text) in first.files {
            assert!(text[..200.min(text.len())].contains(MARKER), "{name}: {path} has no marker");
        }
    }
}

#[test]
fn hostile_text_is_never_copied_into_code() {
    let path = folder("hostile-text");
    fs::write(path.join("forma.json"), r#"{"name": "demo"}"#).unwrap();
    fs::write(path.join("a.tokens.json"), TOKENS).unwrap();
    fs::write(
        path.join("components/part.json"),
        r#"{"role": "text", "description": "HOSTILE */", "style": {"fontFamily": "{evil}"}}"#,
    )
    .unwrap();
    let system = system::load(&path).unwrap();
    for (name, target) in TARGETS {
        for (file, text) in target(&system).unwrap().files {
            for bad in ["x\";", "\\(exit", "${y}", "HOSTILE"] {
                assert!(!text.contains(bad), "{name}: {file} contains {bad}");
            }
        }
    }
}

#[test]
fn bad_components_are_errors() {
    for (i, (component, expected)) in [
        (r#"{}"#, "role must be one of"),
        (r#"{"role": "toaster"}"#, "role must be one of"),
        (r#"{"role": "button", "script": "x"}"#, "unknown property"),
        (r##"{"role": "button", "style": {"background": "#fff"}}"##, "must refer to a token"),
        (r#"{"role": "button", "style": {"background": "{nope}"}}"#, "no token named"),
        (r#"{"role": "button", "style": {"background": "{big}"}}"#, "needs a color token"),
        (r#"{"role": "text", "style": {"radius": "{big}"}}"#, "no property"),
        (r#"{"role": "text", "rules": [{"when": {"state": "pressed"}}]}"#, "no state"),
        (r#"{"role": "text", "rules": [{"when": {"size": "big"}}]}"#, "no option"),
        (r#"{"role": "button", "heading": 1}"#, "heading"),
        (r#"{"role": "button", "options": {"style": ["a"]}}"#, "cannot be the name"),
        (r#"{"role": "button", "options": {"size": []}}"#, "list of values"),
        (r#"{"role": "button", "options": {"size": ["a", "a"]}}"#, "same value twice"),
        (r#"{"role": "button", "options": {"size": ["a'); alert(1)"]}}"#, "lowercase words"),
        (r#"{"role": "button", "options": {"a}b": ["c"]}}"#, "lowercase words"),
        (r#"{"role": "icon"}"#, "needs icons"),
    ]
    .iter()
    .enumerate()
    {
        let errors = errors_of(&format!("bad-{i}"), component);
        assert!(errors.contains(expected), "{component} gave: {errors:?}");
    }
    assert_eq!(errors_of("good", r#"{"role": "button", "style": {"background": "{ink}"}}"#), "");
}

#[test]
fn bad_icons_are_errors() {
    let path = folder("icons");
    fs::write(path.join("forma.json"), r#"{"name": "demo"}"#).unwrap();
    let steps = "L1 1".repeat(6000);
    for icon in [
        r#"{"x": {"viewBox": [0, 0, 9, 9], "path": "<script>"}}"#.to_string(),
        r#"{"x": {"viewBox": [0, 0, 9, 9], "path": ""}}"#.to_string(),
        r#"{"x": {"viewBox": [0, 0, 9, 9], "path": "M0 0L1e300 1"}}"#.to_string(),
        r#"{"x": {"viewBox": [0, 0, 0, 9], "path": "M0 0L1 1"}}"#.to_string(),
        r#"{"x": {"viewBox": [0, 0, 9, 9], "path": "M0 0L1 1", "onclick": "x"}}"#.to_string(),
        r#"{"x": {"viewBox": [0, 0, 9, 9], "path": "M0 0L1 1", "text": "\u001b[2J"}}"#.to_string(),
        r#"{"</svg>": {"viewBox": [0, 0, 9, 9], "path": "M0 0L1 1"}}"#.to_string(),
        format!(r#"{{"x": {{"viewBox": [0, 0, 9, 9], "path": "M0 0{steps}"}}}}"#),
    ] {
        fs::write(path.join("icons.json"), &icon).unwrap();
        assert!(system::load(&path).is_err(), "accepted {}", &icon[..80.min(icon.len())]);
    }
    let arc = r#"{"x": {"viewBox": [1, 1, 9, 9], "path": "M1 1a5 5 0 0 1 5 5z"}}"#;
    fs::write(path.join("icons.json"), arc).unwrap();
    assert_eq!(system::load(&path).map_err(|e| e.join(" ")).unwrap().icons.len(), 1);
}

#[test]
fn reads_stay_inside_the_folder() {
    let (inside, outside) = (folder("inside"), folder("outside"));
    fs::write(inside.join("forma.json"), r#"{"name": "demo"}"#).unwrap();
    fs::write(outside.join("secret.json"), TOKENS).unwrap();
    symlink(outside.join("secret.json"), inside.join("a.tokens.json")).unwrap();
    let errors = system::load(&inside).err().unwrap().join("\n");
    assert!(errors.contains("leads outside"), "{errors}");
}

#[test]
fn writes_only_replace_generated_files() {
    let out = folder("writes");
    let files = |text: &str| {
        let first = ("a.txt".to_string(), format!("{MARKER}{text}"));
        vec![first, ("sub/b.txt".to_string(), format!("{MARKER}{text}"))]
    };
    write(&out, &files("one")).unwrap();
    write(&out, &files("two")).unwrap();
    assert!(fs::read_to_string(out.join("sub/b.txt")).unwrap().ends_with("two"));

    // A file from the user stops the whole build, before anything is written.
    fs::write(out.join("sub/b.txt"), "mine").unwrap();
    assert!(write(&out, &files("three")).is_err());
    assert_eq!(fs::read_to_string(out.join("sub/b.txt")).unwrap(), "mine");
    assert!(fs::read_to_string(out.join("a.txt")).unwrap().ends_with("two"));

    // Links are refused, for a file and for a folder on the way.
    let target = folder("writes-target");
    fs::write(target.join("b.txt"), MARKER).unwrap();
    fs::remove_dir_all(out.join("sub")).unwrap();
    symlink(&target, out.join("sub")).unwrap();
    assert!(write(&out, &files("four")).is_err());
    fs::remove_file(out.join("sub")).unwrap();
    fs::create_dir(out.join("sub")).unwrap();
    symlink(target.join("b.txt"), out.join("sub/b.txt")).unwrap();
    assert!(write(&out, &files("five")).is_err());
    assert_eq!(fs::read_to_string(target.join("b.txt")).unwrap(), MARKER);
}

#[test]
fn approximations_are_reported() {
    let path = folder("notes");
    fs::write(path.join("forma.json"), r#"{"name": "demo"}"#).unwrap();
    fs::write(
        path.join("a.tokens.json"),
        r#"{
            "odd": {"$type": "fontWeight", "$value": 350},
            "even": {"$type": "fontWeight", "$value": 700},
            "size": {"$type": "dimension", "$value": {"value": 0.7, "unit": "rem"}}
        }"#,
    )
    .unwrap();
    let output = crate::targets::apple::build(&system::load(&path).unwrap()).unwrap();
    assert_eq!(output.notes.len(), 2, "{:?}", output.notes);
    assert!(output.files[1].1.contains("CGFloat = 11.2\n"));
    assert!(build("nope", &path, &path).is_err());
}

#[test]
fn colliding_names_are_errors() {
    let path = folder("collisions");
    fs::write(path.join("forma.json"), r#"{"name": "demo"}"#).unwrap();
    let one = r#"{"$type": "number", "$value": 1}"#;
    fs::write(path.join("a.tokens.json"), format!(r#"{{"a": {{"b-c": {one}}}, "a-b": {{"c": {one}}}}}"#)).unwrap();
    let system = system::load(&path).unwrap();
    for (name, target) in TARGETS {
        assert!(target(&system).unwrap_err()[0].contains("a-b.c and a.b-c"), "{name}");
    }

    fs::write(path.join("components/a.json"), r#"{"role": "text", "options": {"b": ["c"]}}"#).unwrap();
    fs::write(path.join("components/a-b.json"), r#"{"role": "text"}"#).unwrap();
    assert!(system::load(&path).err().unwrap()[0].contains("both be named AB"));
}
