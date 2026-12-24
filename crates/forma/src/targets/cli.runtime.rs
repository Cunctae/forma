#![allow(dead_code)]

use std::io::IsTerminal;

/// How many colors the terminal can show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Colors {
    /// Plain text, without any escape codes.
    None,
    Ansi16,
    Ansi256,
    Full,
}

impl Colors {
    /// Reads `NO_COLOR`, `COLORTERM` and `TERM`, and checks that the output is a terminal.
    pub fn detect() -> Self {
        let get = |name| std::env::var(name).unwrap_or_default();
        Self::from(&get("NO_COLOR"), &get("COLORTERM"), &get("TERM"), std::io::stdout().is_terminal())
    }

    fn from(no_color: &str, colorterm: &str, term: &str, is_terminal: bool) -> Self {
        if !no_color.is_empty() || !is_terminal || term.is_empty() || term == "dumb" {
            Colors::None
        } else if colorterm == "truecolor" || colorterm == "24bit" {
            Colors::Full
        } else if term.contains("256") {
            Colors::Ansi256
        } else {
            Colors::Ansi16
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Hovered,
    Pressed,
    Focused,
    Disabled,
    Checked,
}

/// Sizes are in pixels. A character cell counts as 8 by 16.
#[derive(Default)]
struct Style {
    background: Option<Rgb>,
    foreground: Option<Rgb>,
    border_color: Option<Rgb>,
    accent: Option<Rgb>,
    border_width: Option<f64>,
    radius: Option<f64>,
    padding_x: Option<f64>,
    padding_y: Option<f64>,
    gap: Option<f64>,
    font_weight: Option<f64>,
    heading: Option<u8>,
}

const RESET: &str = "\x1b[0m";

#[rustfmt::skip]
const ANSI16: [Rgb; 16] = [
    Rgb(0, 0, 0), Rgb(128, 0, 0), Rgb(0, 128, 0), Rgb(128, 128, 0),
    Rgb(0, 0, 128), Rgb(128, 0, 128), Rgb(0, 128, 128), Rgb(192, 192, 192),
    Rgb(128, 128, 128), Rgb(255, 0, 0), Rgb(0, 255, 0), Rgb(255, 255, 0),
    Rgb(0, 0, 255), Rgb(255, 0, 255), Rgb(0, 255, 255), Rgb(255, 255, 255),
];

fn distance(a: Rgb, b: Rgb) -> i32 {
    let part = |a: u8, b: u8| (i32::from(a) - i32::from(b)).pow(2);
    part(a.0, b.0) + part(a.1, b.1) + part(a.2, b.2)
}

fn nearest16(color: Rgb) -> usize {
    (0..16).min_by_key(|i| distance(color, ANSI16[*i])).unwrap_or(0)
}

/// The closest color in the 6 by 6 by 6 cube or the gray ramp.
fn nearest256(color: Rgb) -> usize {
    let level = |i: usize| if i == 0 { 0 } else { (55 + i * 40) as u8 };
    let cube = (0..216).map(|i| (16 + i, Rgb(level(i / 36), level(i / 6 % 6), level(i % 6))));
    let gray = (0..24).map(|i| (232 + i, Rgb((8 + i * 10) as u8, (8 + i * 10) as u8, (8 + i * 10) as u8)));
    cube.chain(gray).min_by_key(|(_, c)| distance(color, *c)).map_or(0, |(i, _)| i)
}

/// The escape code for these colors, or nothing if there is nothing to change.
fn codes(foreground: Option<Rgb>, background: Option<Rgb>, bold: bool, underline: bool, colors: Colors) -> String {
    if colors == Colors::None {
        return String::new();
    }
    let mut parts: Vec<String> = Vec::new();
    if bold {
        parts.push("1".into());
    }
    if underline {
        parts.push("4".into());
    }
    let mut back = None;
    if let Some(color) = background {
        let Rgb(r, g, b) = color;
        parts.push(match colors {
            Colors::Full => format!("48;2;{r};{g};{b}"),
            Colors::Ansi256 => format!("48;5;{}", nearest256(color)),
            _ => {
                let i = nearest16(color);
                back = Some(i);
                (if i < 8 { 40 + i } else { 92 + i }).to_string()
            }
        });
    }
    if let Some(color) = foreground {
        let Rgb(r, g, b) = color;
        parts.push(match colors {
            Colors::Full => format!("38;2;{r};{g};{b}"),
            Colors::Ansi256 => format!("38;5;{}", nearest256(color)),
            _ => {
                let mut i = nearest16(color);
                // Two different colors can become the same one, which would hide the text.
                if back == Some(i) {
                    i = if matches!(i, 7 | 10 | 11 | 14 | 15) { 0 } else { 15 };
                }
                (if i < 8 { 30 + i } else { 82 + i }).to_string()
            }
        });
    }
    if parts.is_empty() { String::new() } else { format!("\x1b[{}m", parts.join(";")) }
}

/// Styles text. Styled parts inside it return to this style when they end.
fn paint(text: &str, code: &str) -> String {
    if code.is_empty() {
        return text.into();
    }
    format!("{code}{}{RESET}", text.replace(RESET, &format!("{RESET}{code}")))
}

/// Removes control characters, so that text from elsewhere cannot send commands to the terminal.
fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// How many cells the text takes, without escape codes.
// ponytail: covers common wide characters. Joined emoji may be counted too wide; use a
// Unicode width crate if that matters.
fn width(text: &str) -> usize {
    let mut cells = 0;
    let mut in_code = false;
    for c in text.chars() {
        match c {
            '\x1b' => in_code = true,
            _ if in_code => in_code = c != 'm',
            '\u{300}'..='\u{36f}' | '\u{200d}' | '\u{fe0f}' => {}
            '\u{1100}'..='\u{115f}' | '\u{2e80}'..='\u{a4cf}' | '\u{ac00}'..='\u{d7a3}' | '\u{f900}'..='\u{faff}'
            | '\u{fe30}'..='\u{fe6f}' | '\u{ff00}'..='\u{ff60}' | '\u{1f300}'..='\u{1faff}'
            | '\u{20000}'..='\u{3fffd}' => cells += 2,
            _ => cells += 1,
        }
    }
    cells
}

/// Cuts or fills plain text to an exact width.
fn fit(text: &str, cells: usize) -> String {
    let mut result = String::new();
    for c in text.chars() {
        if width(&result) + width(&c.to_string()) > cells {
            break;
        }
        result.push(c);
    }
    let missing = cells - width(&result);
    result + &" ".repeat(missing)
}

fn is_bold(style: &Style) -> bool {
    style.font_weight.is_some_and(|w| w >= 600.0)
}

/// Draws lines inside padding and, if the style has one, a border.
fn boxed(lines: &[String], style: &Style, colors: Colors) -> String {
    let inner = lines.iter().map(|line| width(line)).max().unwrap_or(0);
    let side = " ".repeat((style.padding_x.unwrap_or(0.0) / 8.0).round() as usize);
    let above = (style.padding_y.unwrap_or(0.0) / 16.0) as usize;
    let full = inner + side.len() * 2;
    let code = codes(style.foreground, style.background, is_bold(style), false, colors);
    let empty = vec![" ".repeat(full); above];
    let middle = lines.iter().map(|line| format!("{side}{line}{}{side}", " ".repeat(inner - width(line))));
    let rows = empty.iter().cloned().chain(middle).chain(empty.iter().cloned());

    if style.border_width.unwrap_or(0.0) <= 0.0 {
        return rows.map(|row| paint(&row, &code)).collect::<Vec<_>>().join("\n");
    }
    let border = codes(style.border_color, None, false, false, colors);
    let round = style.radius.unwrap_or(0.0) > 0.0;
    let [a, b, c, d] = if round { ["╭", "╮", "╰", "╯"] } else { ["┌", "┐", "└", "┘"] };
    let wall = paint("│", &border);
    let line = "─".repeat(full);
    let mut result = vec![paint(&format!("{a}{line}{b}"), &border)];
    result.extend(rows.map(|row| format!("{wall}{}{wall}", paint(&row, &code))));
    result.push(paint(&format!("{c}{line}{d}"), &border));
    result.join("\n")
}

fn button(label: &str, style: &Style, colors: Colors) -> String {
    boxed(&[clean(label)], style, colors)
}

fn text(text: &str, style: &Style, colors: Colors) -> String {
    let bold = is_bold(style) || style.heading.is_some();
    let code = codes(style.foreground, style.background, bold, style.heading == Some(1), colors);
    paint(&clean(text), &code)
}

fn avatar(content: &str, style: &Style, colors: Colors) -> String {
    text(&format!(" {} ", clean(content)), style, colors)
}

fn card(content: &str, style: &Style, colors: Colors) -> String {
    let lines: Vec<String> = content.lines().map(String::from).collect();
    boxed(&lines, style, colors)
}

fn input(value: &str, placeholder: &str, cells: usize, style: &Style, colors: Colors) -> String {
    let value = clean(if value.is_empty() { placeholder } else { value });
    boxed(&[fit(&value, cells)], style, colors)
}

fn checkbox(label: &str, checked: bool, style: &Style, colors: Colors) -> String {
    let border = codes(style.border_color, None, false, false, colors);
    let mark = paint(if checked { "✓" } else { " " }, &codes(style.foreground, style.background, true, false, colors));
    format!("{}{mark}{} {}", paint("[", &border), paint("]", &border), clean(label))
}

fn slider(part: f64, cells: usize, style: &Style, colors: Colors) -> String {
    let part = if part.is_finite() { part.clamp(0.0, 1.0) } else { 0.0 };
    let last = cells.saturating_sub(1);
    let done = (part * last as f64).round() as usize;
    let accent = codes(style.accent, None, false, false, colors);
    let track = codes(style.background, None, false, false, colors);
    paint(&("━".repeat(done) + "●"), &accent) + &paint(&"─".repeat(last - done), &track)
}

fn progress(part: Option<f64>, cells: usize, style: &Style, colors: Colors) -> String {
    let rest = if colors == Colors::None { "░" } else { "█" };
    let track = codes(style.background, None, false, false, colors);
    let Some(part) = part.filter(|p| p.is_finite()) else {
        return paint(&"▒".repeat(cells), &codes(style.accent, style.background, false, false, colors));
    };
    let done = (part.clamp(0.0, 1.0) * cells as f64).round() as usize;
    let accent = codes(style.accent, None, false, false, colors);
    paint(&"█".repeat(done), &accent) + &paint(&rest.repeat(cells - done), &track)
}

fn separator(vertical: bool, cells: usize, style: &Style, colors: Colors) -> String {
    let code = codes(style.border_color, None, false, false, colors);
    if vertical { vec![paint("│", &code); cells].join("\n") } else { paint(&"─".repeat(cells), &code) }
}
