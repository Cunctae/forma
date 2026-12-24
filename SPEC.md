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

Themes and per-platform values will use the standard's [resolver format](https://www.designtokens.org/TR/2025.10/resolver/): one modifier named `theme` (light, dark) and one named `platform` (web, apple, android, windows, linux, cli). This is not implemented yet.

### Components

A component definition states what a component is, which options it has and which tokens it uses. It contains no code.

```json
{
  "role": "button",
  "options": {
    "variant": ["outlined", "filled"],
    "size": ["small", "medium", "large"]
  },
  "style": {
    "background": "{White}",
    "borderColor": "{Black}",
    "borderWidth": "{border.strong}",
    "radius": "{radius.medium}"
  },
  "rules": [
    { "when": { "variant": "filled" }, "style": { "background": "{Primary-600}" } },
    { "when": { "variant": "filled", "state": "pressed" }, "style": { "background": "{Primary-300}" } }
  ]
}
```

- `role` selects the native control, its accessibility behavior, and what can be styled.
- `options` are the choices a developer makes. The first value of each is the default.
- `style` always applies. Each of the `rules` applies when everything in `when` is true, and the later rule wins.
- Styles refer to tokens. A literal value such as `#fff` is an error.
- Content such as a label, a value or an event is not part of the definition, because each native control already has its own way to take it.

| Role | Styles | States |
| --- | --- | --- |
| `button` | `background` `foreground` `borderColor` `borderWidth` `radius` `paddingX` `paddingY` `fontSize` `fontWeight` `fontFamily` `shadow` `transition` | `hovered` `pressed` `focused` `disabled` |
| `input` | the same as `button` | `hovered` `focused` `disabled` |
| `checkbox` | `background` `foreground` `borderColor` `borderWidth` `radius` `width` `height` | `hovered` `checked` `disabled` |
| `slider` | `background` `accent` `foreground` `height` | `disabled` |
| `progress` | `background` `accent` `radius` `height` | |
| `text` | `foreground` `fontSize` `fontWeight` `fontFamily` | |
| `icon` | `foreground` `width` `height` | |
| `avatar` | `background` `foreground` `borderColor` `borderWidth` `radius` `width` `height` `fontSize` | |
| `card` | `background` `foreground` `borderColor` `borderWidth` `radius` `paddingX` `paddingY` `gap` `shadow` | |
| `separator` | `borderColor` `borderWidth` | |

In a slider or progress bar, `background` is the track and `accent` is the filled part. In a slider or checkbox, `foreground` is the thumb or the check mark. A `text` component or rule may set `heading` to a level from 1 to 6.

A `card` places its content in a row with a `gap`. Any other layout belongs to the application.

### Icons

An icon is a name, a view box and SVG path data. SVG files themselves are not read. The command line uses `text` instead.

```json
{
  "x": { "viewBox": [0, 0, 15, 15], "path": "M2 3L3 2L13 12L12 13ZM12 2L13 3L3 13L2 12Z", "text": "✕" }
}
```

### Files

```text
cunctum/
  forma.json            { "name": "cunctum" }, which becomes the prefix of every component
  *.tokens.json         tokens, in one or more files
  components/*.json     one component per file, named after the file
  icons.json            icons
```

## Targets

| Target | Output | Built on |
| --- | --- | --- |
| `web` | CSS custom properties, custom elements | HTML and CSS, with no framework |
| `apple` | Swift package | SwiftUI, for iOS, iPadOS and macOS |
| `android` | Kotlin source files | Jetpack Compose |
| `windows` | C# controls, and a resource dictionary with the tokens | WinUI 3 |
| `linux` | C source files with functions that create styled widgets | GTK 4 |
| `cli` | Rust module with styles and text components | ANSI escape codes, with no dependencies |

The same button, used on two targets:

```html
<cunctum-button variant="filled" size="medium">Save</cunctum-button>
```

```swift
Button("Save") { save() }
    .buttonStyle(.cunctumButton(size: .medium, variant: .filled))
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

[Cunctum UI](https://github.com/Cunctae/cunctum-ui) is the first system to go through this. It has eight components: avatar, button, card, icon, input, label, progress and separator. Its input covers several native controls, so the definition splits it into `input`, `checkbox` and `slider`.

## Compiler

```text
definition files -> parse -> validate -> resolve -> target -> native source files
```

| Command | Result |
| --- | --- |
| `forma check <folder>` | Validates the design system for every target and writes nothing |
| `forma build --target apple --out <folder> <folder>` | Generates the code for one target |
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
7. **Icons are path data only.** The path is parsed and written again from its numbers. SVG files are not read, so scripts and links in them cannot matter.
8. **No unsafe Rust.** Forma's own crates use `#![forbid(unsafe_code)]`.
9. **Supply chain.** Dependencies are few, locked and checked for known vulnerabilities in CI. GitHub Actions are pinned to a commit. Releases are built in CI with signed provenance.

Rules 1 to 7 each need a test with hostile input before the first release.

## Milestones

All five are done. Themes and the other token types are not part of a milestone yet.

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

- How should custom fonts be packaged, given that their licenses may not allow redistribution?
