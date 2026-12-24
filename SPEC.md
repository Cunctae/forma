# Forma specification

Status: draft 0. Any part can change until version 1.0. The [readme](README.md) says what works today.

## Purpose

Define a design system once and compile it into native code for web, mobile, desktop and the command line.

The definition belongs to no platform. Each platform gets code written against its own APIs: SwiftUI on Apple platforms, Jetpack Compose on Android, CSS and custom elements on the web. Forma does not ship a shared runtime or draw its own controls.

## Names

| Name | Meaning | Role |
| --- | --- | --- |
| **Forma** (`@cunctae/forma`) | Latin for "form, shape" | The design system format, the compiler and the `forma` command |
| **Tessera** (`@cunctae/tessera`) | Latin for a single mosaic tile | The token layer, which also works without the rest of Forma |

Everything a developer types daily keeps a plain English name: tokens, components, icons, themes, targets.

Both packages live in this repository. The names `forma` and `tessera` belong to unrelated projects on crates.io, so the Rust crates are `cunctae-forma` and `cunctae-tessera`.

## What a design system contains

### Tokens

Tokens are named values such as colors, dimensions, type styles, durations and shadows.

Tessera reads the [Design Tokens format, version 2025.10](https://www.designtokens.org/TR/2025.10/format/), from the Design Tokens Community Group. It does not add a format of its own, so files can move between Forma and other tools that support the standard.

```json
{
  "color": {
    "$type": "color",
    "primary": {
      "600": {
        "$value": {
          "colorSpace": "srgb",
          "components": [0.5804, 0.2431, 0.051],
          "hex": "#943e0d"
        }
      }
    }
  }
}
```

Themes and per-platform values use the standard's [resolver format](https://www.designtokens.org/TR/2025.10/resolver/): one modifier named `theme` (light, dark) and one named `platform` (web, apple, android, windows, linux, cli).

### Components

A component definition states what a component is, which options it has and which tokens it uses. It contains no code.

```json
{
  "name": "button",
  "role": "button",
  "props": {
    "label": { "type": "text", "required": true },
    "variant": { "type": "choice", "options": ["outlined", "filled"], "default": "outlined" },
    "size": { "type": "choice", "options": ["small", "medium", "large"], "default": "small" }
  },
  "events": ["press"],
  "base": {
    "border": "{border.strong}",
    "radius": "{radius.medium}"
  },
  "rules": [
    {
      "when": { "variant": "filled" },
      "use": { "background": "{color.primary.600}", "text": "{color.white}" }
    },
    {
      "when": { "variant": "filled", "state": "pressed" },
      "use": { "background": "{color.primary.300}" }
    }
  ]
}
```

- `role` is required. It selects the native control and its accessibility behavior.
- Interactive components must have a label that assistive technology can read.
- When several rules match, the later rule wins.
- Names that clash with a target's reserved names are errors. For example, a prop named `style` would clash with the HTML attribute.

### Icons

An icon is a name, a view box and path data. Each target converts it to its native vector format. The command line uses a text character that the definition supplies.

## Targets

| Target | Output | Built on |
| --- | --- | --- |
| `web` | CSS custom properties, custom elements | HTML and CSS, with no framework |
| `apple` | Swift package | SwiftUI, for iOS, iPadOS and macOS |
| `android` | Kotlin module | Jetpack Compose |
| `windows` | Resource dictionaries and controls | WinUI 3 |
| `linux` | Stylesheet and widgets | GTK 4 |
| `cli` | Styles and text components | ANSI escape codes |

The same button, used on two targets:

```html
<cunctum-button variant="filled" size="medium">Save</cunctum-button>
```

```swift
Button("Save") { save() }
    .buttonStyle(.cunctum(.filled, size: .medium))
```

### Rules for every target

1. **Native first.** Use the platform's own control when one exists, so focus, keyboard, screen reader and text size support come from the platform.
2. **Native units.** `px` becomes points on Apple platforms and `dp` on Android. `rem` follows the user's text size setting. The command line rounds to character cells.
3. **No silent loss.** Some values have no equivalent, such as a shadow in a terminal. The build lists everything it approximated or dropped, for each target.
4. **Color fallback.** The command line falls back from 24-bit to 256 to 16 colors and respects `NO_COLOR`.
5. **Repeatable output.** The same input and version produce the same bytes, so generated code can be reviewed as a diff.

## Bringing in an existing design system

`forma import` reads CSS custom properties and prints a token file.

Components are not converted automatically. Code written for the web mixes appearance, structure and behavior, and a translation into SwiftUI could not be trusted. Each component is described once as a Forma definition, and every target, including the web, is then generated from it.

[Cunctum UI](https://github.com/Cunctae/cunctum-ui) is the first system to go through this. It has eight components: avatar, button, card, icon, input, label, progress and separator.

## Compiler

```text
definition files -> parse -> validate -> resolve -> target -> native source files
```

| Command | Result |
| --- | --- |
| `forma check` | Validates the definition and writes nothing |
| `forma build --target apple` | Generates code for one target |
| `forma import styles.css` | Prints a token file made from CSS custom properties |

The compiler is written in Rust:

- It is memory-safe without a garbage collector, which matters for a tool that parses files from other people. C and C++ match its speed but not that safety.
- It produces a single executable, so a Swift or Kotlin team does not need Node.js.
- It also compiles to WebAssembly, which leaves room for a browser version.

Releases are prebuilt executables. The npm packages contain the same executables and run no install scripts.

## Security

Forma turns files into source code that ships inside applications. A definition from someone else must be safe to compile, so all input is treated as untrusted.

1. **Definitions are data.** They cannot contain scripts, and the compiler does not load plugins.
2. **No network.** `check`, `build` and `import` never open a connection. References to remote files are errors.
3. **Reads stay in the project.** Paths and symbolic links that lead outside the project folder are errors.
4. **Writes stay in the output folder.** Forma does not overwrite a file it did not generate.
5. **No code injection.** Every value is parsed into a type and then encoded for the target language. Input text is never copied into generated code as is. Names become valid identifiers, and two names that become the same identifier are an error.
6. **Limits.** File size, nesting depth, token count and reference chains are capped. Circular references are errors.
7. **Icons are path data only.** Scripts, event handlers and external references in SVG files are rejected.
8. **No unsafe Rust.** Forma's own crates use `#![forbid(unsafe_code)]`.
9. **Supply chain.** Dependencies are few, locked and checked for known vulnerabilities in CI. GitHub Actions are pinned to a commit. Releases are built in CI with signed provenance.

Rules 1 to 7 each need a test with hostile input before the first release.

## Milestones

1. **Tokens.** Tessera parses, validates and resolves tokens, with output for `web` and `apple`. Done when Cunctum UI's tokens build for both.
2. **First component.** The button builds for `web` and `apple` from one definition.
3. **Full set.** Icons and the other Cunctum UI components build for `web` and `apple`.
4. **More platforms.** `android` and `cli`.
5. **Desktop.** `windows` and `linux`. macOS is already covered by `apple`.

## Not included

- A visual design editor.
- Application logic, navigation or data loading.
- Identical pixels on every platform. The goal is one recognizable design that feels native on each.
- Converting arbitrary web components into native code.

## Open questions

- Should layout inside a component (rows, columns, spacing) be part of the first component version?
- Which command line library should the `cli` target support first?
- How should custom fonts be packaged, given that their licenses may not allow redistribution?
