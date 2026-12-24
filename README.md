# Forma

Define a design system once. Get native code for web, mobile, desktop and the command line.

> **Status: early development.** Everything in the table below works, but there is no release yet and the format can still change. Themes such as dark mode are not supported yet. The full design is in [SPEC.md](SPEC.md), and feedback on it is welcome.

## The idea

A design system is usually built for one platform and then rebuilt by hand for the next. Forma keeps a single definition that belongs to no platform and compiles it into code that uses each platform's own APIs.

One color token, for example, is meant to become:

| Target | Output |
| --- | --- |
| Web | `--color-primary-600: #943e0d;` |
| SwiftUI | `static let colorPrimary600 = Color(.sRGB, red: 0.5804, green: 0.2431, blue: 0.051)` |
| Jetpack Compose | `val Primary600 = Color(0xFF943E0D)` |
| Command line | `\x1b[38;2;148;62;13m` |

Components work the same way: a button defined once becomes a custom element on the web, a `ButtonStyle` in SwiftUI and a composable function on Android.

## Try it

You need [Rust](https://www.rust-lang.org/tools/install). The [example](examples/cunctum) is the definition of Cunctum UI, with ten components. From this folder:

```sh
cargo run -- check examples/cunctum
cargo run -- build --target web --out dist/web examples/cunctum
cargo run -- build --target apple --out dist/apple examples/cunctum
```

The [checks](checks) folder has a small program for each target that uses the generated code.

To start from the CSS custom properties you already have:

```sh
cargo run -- import styles.css > my.tokens.json
```

Forma supports these token types: color (`srgb` and `display-p3`), dimension, font family, font weight, duration, cubic Bézier, number and single shadows. Anything else in the [Design Tokens format](https://www.designtokens.org/TR/2025.10/format/) is reported as an error, never skipped. That includes the other composite types, `$ref`, `$extends`, `$root` and resolver files.

## Parts

- **Forma** (`@cunctae/forma`) is the design system format and its compiler. *Forma* is Latin for "form, shape".
- **Tessera** (`@cunctae/tessera`) is the token layer. A *tessera* is a single tile in a mosaic: small pieces that make one picture.

Components, icons, themes and targets keep their plain English names.

## Targets

| Target | Platform | Built on | Works today |
| --- | --- | --- | --- |
| `web` | Web | CSS custom properties and custom elements | Yes |
| `apple` | iOS 17, macOS 14 | SwiftUI | Yes |
| `android` | Android 7 | Jetpack Compose, Material 3 1.5 | Yes |
| `cli` | Command line | Rust and ANSI escape codes | Yes |
| `linux` | Linux | C and GTK 4.12 | Yes |
| `windows` | Windows | WinUI 3 | Planned |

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
