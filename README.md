# Forma

Define a design system once. Get native code for web, mobile, desktop and the command line.

> **Status: early development.** Tokens can be built for the web and SwiftUI. Components, icons, themes and the other platforms do not work yet, and there is no release. The plan is in [SPEC.md](SPEC.md), and feedback on it is welcome.

## The idea

A design system is usually built for one platform and then rebuilt by hand for the next. Forma keeps a single definition that belongs to no platform and compiles it into code that uses each platform's own APIs.

One color token, for example, is meant to become:

| Target | Output |
| --- | --- |
| Web | `--color-primary-600: #943e0d;` |
| SwiftUI | `static let colorPrimary600 = Color(.sRGB, red: 0.5804, green: 0.2431, blue: 0.051)` |
| Jetpack Compose | `val Primary600 = Color(0xFF943E0D)` |
| Command line | `\x1b[38;2;148;62;13m` |

Components work the same way: a button defined once becomes a custom element on the web and a `ButtonStyle` in SwiftUI.

## Try it

You need [Rust](https://www.rust-lang.org/tools/install). From this folder:

```sh
cargo run -- check examples/cunctum.tokens.json
cargo run -- build --target web examples/cunctum.tokens.json > tokens.css
cargo run -- build --target apple examples/cunctum.tokens.json > Tokens.swift
```

The Swift file needs iOS 17 or macOS 14. In SwiftUI, use a token as `Tokens.primary600`.

To start from the CSS custom properties you already have:

```sh
cargo run -- import styles.css > my.tokens.json
```

Tessera supports these token types: color (`srgb` and `display-p3`), dimension, font family, font weight, duration, cubic Bézier and number. Anything else in the [Design Tokens format](https://www.designtokens.org/TR/2025.10/format/) is reported as an error, never skipped. That includes composite types such as shadow and typography, `$ref`, `$extends`, `$root` and resolver files.

## Parts

- **Forma** (`@cunctae/forma`) is the design system format and its compiler. *Forma* is Latin for "form, shape".
- **Tessera** (`@cunctae/tessera`) is the token layer. A *tessera* is a single tile in a mosaic: small pieces that make one picture.

Components, icons, themes and targets keep their plain English names.

## Planned targets

| Platform | Built on |
| --- | --- |
| Web | CSS custom properties and custom elements |
| iOS, iPadOS, macOS | SwiftUI |
| Android | Jetpack Compose |
| Windows | WinUI 3 |
| Linux | GTK 4 |
| Command line | ANSI escape codes |

Web and SwiftUI come first. [Cunctum UI](https://github.com/Cunctae/cunctum-ui) will be the first design system to use Forma.

## Principles

- **Native first.** Generated code uses the platform's own controls and accessibility support.
- **Open standard.** Tokens use the [Design Tokens format](https://www.designtokens.org/TR/2025.10/format/).
- **No silent loss.** The build reports anything a platform cannot represent.
- **Secure by default.** Definitions are data, never code. The compiler, written in Rust, treats every file as untrusted and does not use the network.

## Contributing

Commits follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), for example `feat(tessera): parse color tokens`. Turn on the commit message check after cloning:

```sh
git config core.hooksPath .githooks
```

To report a vulnerability, follow [SECURITY.md](SECURITY.md) instead of opening an issue.

## License

[MIT](LICENSE)

Forma is part of [Cunctae](https://github.com/Cunctae), Latin for "all".
