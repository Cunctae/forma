#[path = "../../dist/cli/cunctum.rs"]
mod cunctum;

use cunctum::*;

fn gallery(colors: Colors) -> String {
    let (small, medium) = (CunctumButtonSize::Small, CunctumButtonSize::Medium);
    let (outlined, filled) = (CunctumButtonVariant::Outlined, CunctumButtonVariant::Filled);
    let title = cunctum_label("Title", CunctumLabelKind::H2, colors);
    let avatar = cunctum_avatar("🥸", CunctumAvatarSize::Medium, colors);
    let icons = CunctumIconName::ALL.iter().map(|icon| cunctum_icon(*icon, colors));
    [
        cunctum_button("Save", small, outlined, &[], colors),
        cunctum_button("Save", medium, filled, &[], colors),
        cunctum_button("Pressed", small, filled, &[State::Pressed], colors),
        cunctum_button("Disabled", small, filled, &[State::Disabled], colors),
        cunctum_input("", "Email", 20, &[], colors),
        cunctum_input("ada@example.com", "Email", 20, &[State::Focused], colors),
        cunctum_checkbox("Agree", &[], colors),
        cunctum_checkbox("Checked", &[State::Checked], colors),
        cunctum_slider(0.25, 30, &[], colors),
        cunctum_label("Heading", CunctumLabelKind::H1, colors),
        cunctum_label("Small text", CunctumLabelKind::P12, colors),
        icons.collect::<Vec<_>>().join(" "),
        cunctum_card(&format!("{avatar} {title}\nDescription"), colors),
        cunctum_progress(Some(0.5), 30, colors),
        cunctum_progress(None, 30, colors),
        cunctum_separator(false, 30, colors),
    ]
    .join("\n")
}

fn main() {
    let (small, filled) = (CunctumButtonSize::Small, CunctumButtonVariant::Filled);

    // Full color uses the exact token values.
    let button = cunctum_button("Save", small, filled, &[], Colors::Full);
    assert!(button.contains("\x1b[48;2;148;62;13;38;2;255;255;255m  Save  \x1b[0m"), "{button:?}");
    assert_eq!(tokens::PRIMARY_600, Rgb(148, 62, 13));

    // The later rule wins, as in every other target.
    let disabled = cunctum_button("Save", small, filled, &[State::Pressed, State::Disabled], Colors::Full);
    assert!(disabled.contains("48;2;250;250;250"), "{disabled:?}");

    // Fewer colors, and none at all.
    assert!(cunctum_button("Save", small, filled, &[], Colors::Ansi256).contains("48;5;"));
    assert!(cunctum_button("Save", small, filled, &[], Colors::Ansi16).contains("\x1b[41;97m"));
    let plain = gallery(Colors::None);
    assert!(!plain.contains('\x1b'));
    assert_eq!(cunctum_button("Save", small, filled, &[], Colors::None), "╭────────╮\n│  Save  │\n╰────────╯");
    assert_eq!(cunctum_progress(Some(0.5), 4, Colors::None), "██░░");
    assert_eq!(cunctum_slider(f64::NAN, 3, &[], Colors::None), "●──");
    assert_eq!(cunctum_slider(9.0, 0, &[], Colors::None), "●");

    // Every line of a box has the same width, also with emoji and styled text inside.
    let card = cunctum_card("🥸 Ada\nx", Colors::None);
    let widths: Vec<usize> = card.lines().map(|l| l.chars().count() + l.matches('🥸').count()).collect();
    assert!(widths.iter().all(|w| *w == widths[0]), "{card}");

    // Text cannot send commands to the terminal.
    let hostile = cunctum_label("a\x1b]0;title\x07b\x1b[2J", CunctumLabelKind::P16, Colors::None);
    assert!(!hostile.contains('\x1b') && !hostile.contains('\x07'));

    if std::env::args().nth(1).as_deref() == Some("show") {
        println!("{}", gallery(Colors::Full));
    }
    println!("all command line checks passed");
}
