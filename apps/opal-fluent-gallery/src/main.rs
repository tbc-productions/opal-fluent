//! Every shared Fluent control on one page, for checking them by eye.
//!
//! `opal-fluent-gallery [--dark | --light] [--long] [--expand] [--colour]
//! [--combo focus|open|long] [--size WxH] [--scroll Y] [--shot FILE]`:
//! `--long` starts with worst-case text, `--expand` opens the gallery
//! picker's flyout and `--colour` the colour picker's, `--combo` gives the
//! first combo box the keyboard or opens its list or the long one,
//! `--scroll` starts scrolled down `Y` pixels, and `--shot` saves a
//! picture of the window and quits.

use std::error::Error;
use std::path::PathBuf;

use slint::ComponentHandle as _;

/// Code generated from the Slint files.
#[allow(missing_docs, clippy::all, clippy::pedantic)]
mod generated {
    slint::include_modules!();
}

use generated::{
    ColourTools, ComboTools, Completed, DateTools, FieldEdit, FieldRun, FieldTextTools,
    GalleryItem, GalleryTools, GalleryWindow, HelpTips, InfoBarText, MenuChoice, Menus, Motion,
    Palette, ParsedColour, ReorderItem, TagTools, TemplateEdit, TemplateLine, TemplateToken,
    TemplateTools, TimeFields, ToggleText, TokenPart,
};

#[derive(Default)]
struct Args {
    scheme: Option<slint::language::ColorScheme>,
    long: bool,
    expand: bool,
    colour: bool,
    combo: Option<String>,
    size: Option<(f32, f32)>,
    scroll: f32,
    shot: Option<PathBuf>,
}

impl Args {
    fn parse() -> Result<Self, String> {
        let mut args = Self::default();
        let mut iter = std::env::args().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--dark" => args.scheme = Some(slint::language::ColorScheme::Dark),
                "--light" => args.scheme = Some(slint::language::ColorScheme::Light),
                "--long" => args.long = true,
                "--expand" => args.expand = true,
                "--colour" => args.colour = true,
                "--combo" => {
                    args.combo = Some(iter.next().ok_or("--combo needs focus, open or long")?);
                }
                "--shot" => {
                    args.shot = Some(PathBuf::from(iter.next().ok_or("--shot needs a file")?));
                }
                "--scroll" => {
                    let y = iter.next().ok_or("--scroll needs a number of pixels")?;
                    args.scroll = y
                        .parse()
                        .map_err(|_| format!("--scroll wants pixels, not {y}"))?;
                }
                "--size" => {
                    let size = iter.next().ok_or("--size needs WIDTHxHEIGHT")?;
                    args.size = size
                        .split_once('x')
                        .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
                    if args.size.is_none() {
                        return Err(format!("--size wants WIDTHxHEIGHT, not {size}"));
                    }
                }
                other => return Err(format!("unknown option {other}")),
            }
        }
        Ok(args)
    }
}

fn texts() -> opal_fluent::Texts {
    let text = |s: &str| s.to_owned();
    opal_fluent::Texts {
        help_tip_button: text("Help"),
        help_tip_close: text("Close"),
        dialog_close: text("Close"),
        info_informational: text("Information"),
        info_success: text("Success"),
        info_warning: text("Warning"),
        info_error: text("Error"),
        tags_add: text("Add tag"),
        tags_remove: text("Remove tag"),
        colour_choose: text("Choose a colour"),
        colour_shade: text("Shade"),
        colour_hue: text("Hue"),
        colour_hex: text("Hex"),
        colour_red: text("Red"),
        colour_green: text("Green"),
        colour_blue: text("Blue"),
        colour_select: text("OK"),
        colour_swatches: text("Theme colours"),
        colour_cancel: text("Cancel"),
        colour_none: text("None"),
        time_hours: text("hours"),
        time_minutes: text("minutes"),
        time_seconds: text("seconds"),
        time_period: text("am or pm"),
        time_hours_empty: text("hh"),
        time_minutes_empty: text("mm"),
        time_seconds_empty: text("ss"),
        time_am: text("am"),
        time_pm: text("pm"),
        time_open_picker: text("Choose a time"),
        time_clear: text("Clear time"),
        time_accept: text("OK"),
        time_cancel: text("Cancel"),
        toggle_on: text("On"),
        toggle_off: text("Off"),
    }
}

/// Sample layers for the panes card, which the list's drags and eye
/// buttons change.
fn show_layers(ui: &GalleryWindow) {
    use slint::Model as _;
    let layer = |title: &str, detail: &str, locked: bool| ReorderItem {
        title: title.into(),
        detail: detail.into(),
        locked,
        ..ReorderItem::default()
    };
    let layers = std::rc::Rc::new(slint::VecModel::from(vec![
        layer("Title", "", false),
        layer("Subtitle", "", false),
        layer("Logo", "", false),
        layer("Photo", "From the library", false),
        layer("Background", "", true),
    ]));
    ui.set_layers(slint::ModelRc::from(layers.clone()));
    let moving = layers.clone();
    ui.on_layer_moved(move |from, to| {
        let (Ok(from), Ok(to)) = (usize::try_from(from), usize::try_from(to)) else {
            return;
        };
        if from < moving.row_count() && to < moving.row_count() {
            let item = moving.remove(from);
            moving.insert(to, item);
        }
    });
    ui.on_layer_toggled(move |index| {
        let Ok(index) = usize::try_from(index) else {
            return;
        };
        if let Some(mut item) = layers.row_data(index) {
            item.hidden = !item.hidden;
            layers.set_row_data(index, item);
        }
    });
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// A day since 1 January 1970 as its year, month (1 to 12), day and
/// weekday (0 for Monday), by Howard Hinnant's civil calendar algorithm.
fn civil(days: i32) -> (i32, usize, i32, usize) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i32::from(month <= 2);
    let weekday = (days + 3).rem_euclid(7);
    (
        year,
        usize::try_from(month).unwrap_or(1),
        day,
        usize::try_from(weekday).unwrap_or(0),
    )
}

/// The date field's words, in the gallery's English.
fn install_dates(ui: &GalleryWindow) {
    let tools = ui.global::<DateTools<'_>>();
    tools.on_format(|days| {
        let (year, month, day, weekday) = civil(days);
        format!(
            "{} {day} {} {year}",
            &WEEKDAYS[weekday][..3],
            &MONTHS[month - 1][..3]
        )
        .into()
    });
    tools.on_spoken(|days| {
        let (year, month, day, weekday) = civil(days);
        format!("{} {day} {} {year}", WEEKDAYS[weekday], MONTHS[month - 1]).into()
    });
    tools.on_month_title(|year, month| {
        let name = usize::try_from(month - 1)
            .ok()
            .and_then(|m| MONTHS.get(m))
            .unwrap_or(&"");
        format!("{name} {year}").into()
    });
    let short: Vec<slint::SharedString> = WEEKDAYS.iter().map(|d| d[..2].into()).collect();
    tools.set_weekdays(slint::ModelRc::new(slint::VecModel::from(short)));
    tools.set_previous_month("Previous month".into());
    tools.set_next_month("Next month".into());
    tools.set_calendar("Calendar".into());
    tools.set_clear("Clear date".into());
}

/// Completes a name from the sample names, keeping what was typed.
fn complete(names: &[&str], typed: &str) -> Completed {
    let lower = typed.to_lowercase();
    names
        .iter()
        .find(|name| name.to_lowercase().starts_with(&lower) && name.len() >= typed.len())
        .map_or_else(Completed::default, |name| Completed {
            text: (*name).into(),
            typed_end: i32::try_from(typed.len()).unwrap_or(0),
            end: i32::try_from(name.len()).unwrap_or(0),
        })
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    let ui = GalleryWindow::new()?;
    opal_fluent::install!(ui, texts());
    opal_fluent::install_templates!(ui);
    if let Some(scheme) = args.scheme {
        ui.global::<Palette<'_>>().set_color_scheme(scheme);
    }
    ui.set_long(args.long);
    if args.long {
        ui.set_letter(
            "Dear {name}, thank you for coming along on {date}. We loved having you, and the photos from {date} are ready whenever you are. With love from all of us, see you again soon, {name}!".into(),
        );
    }
    show_layers(&ui);
    install_dates(&ui);
    ui.on_complete(|typed| {
        complete(
            &[
                "Alex Morgan",
                "Jordan Patel",
                "Sam Lee",
                "Samira Khan",
                "Taylor Nguyen",
            ],
            &typed,
        )
    });
    if let Some((width, height)) = args.size {
        ui.window().set_size(slint::LogicalSize::new(width, height));
    }
    let Some(path) = args.shot else {
        return Ok(ui.run()?);
    };
    ui.global::<Motion<'_>>().set_reduce(true);
    ui.show()?;
    ui.set_scroll_y(-args.scroll);
    if args.expand {
        ui.invoke_expand_picker();
    }
    if args.colour {
        ui.invoke_open_colour();
    }
    if let Some(combo) = &args.combo {
        ui.invoke_show_combo(combo.into());
    }
    let weak = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(600), move || {
        if let Some(ui) = weak.upgrade()
            && let Err(error) = save_snapshot(&ui, &path)
        {
            eprintln!("couldn’t save {}: {error}", path.display());
        }
        let _ = slint::quit_event_loop();
    });
    slint::run_event_loop()?;
    Ok(())
}

fn save_snapshot(ui: &GalleryWindow, path: &PathBuf) -> Result<(), Box<dyn Error>> {
    let pixels = ui.window().take_snapshot()?;
    let file = std::fs::File::create(path)?;
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        pixels.width(),
        pixels.height(),
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use i_slint_backend_testing::{AccessibleRole, ElementHandle};
    use slint::platform::PointerEventButton;

    use super::*;

    /// The gallery's drop-downs, driven with the pointer as a person
    /// would. One click opens the list, whether or not the drop-down
    /// had the keyboard, and a click beside it closes it; one that's off
    /// stays shut.
    #[test]
    fn one_click_opens_a_drop_down() {
        i_slint_backend_testing::init_no_event_loop();
        let ui = GalleryWindow::new().unwrap();
        opal_fluent::install!(ui, texts());
        // Tall enough that every control is in the window.
        ui.window()
            .set_size(slint::LogicalSize::new(1400.0, 8000.0));
        ui.show().unwrap();

        let drop_downs: Vec<_> = ElementHandle::find_by_accessible_label(&ui, "Case")
            .filter(|e| e.accessible_role() == Some(AccessibleRole::Combobox))
            .collect();
        assert_eq!(drop_downs.len(), 2);
        let (on, off) = (&drop_downs[0], &drop_downs[1]);
        assert_eq!(on.accessible_expanded(), Some(false));
        on.mock_single_click(PointerEventButton::Left);
        assert_eq!(
            on.accessible_expanded(),
            Some(true),
            "opens on the first click"
        );

        // A click beside the list closes it, and it says so.
        let beside = slint::LogicalPosition::new(1390.0, 10.0);
        let window = ui.window();
        window.dispatch_event(slint::platform::WindowEvent::PointerPressed {
            position: beside,
            button: PointerEventButton::Left,
        });
        window.dispatch_event(slint::platform::WindowEvent::PointerReleased {
            position: beside,
            button: PointerEventButton::Left,
        });
        assert_eq!(on.accessible_expanded(), Some(false), "closes beside");
        on.mock_single_click(PointerEventButton::Left);
        assert_eq!(on.accessible_expanded(), Some(true), "opens again");

        off.mock_single_click(PointerEventButton::Left);
        assert_eq!(off.accessible_expanded(), Some(false));
    }

    /// Clicks the window at `position`.
    fn click(window: &slint::Window, position: slint::LogicalPosition) {
        window.dispatch_event(slint::platform::WindowEvent::PointerPressed {
            position,
            button: PointerEventButton::Left,
        });
        window.dispatch_event(slint::platform::WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        });
    }

    /// The gallery with its colour picker's flyout open and the eyedropper
    /// pressed, and where the picker and its first sample (red) are.
    fn sampling() -> (GalleryWindow, slint::LogicalPosition) {
        i_slint_backend_testing::init_no_event_loop();
        let ui = GalleryWindow::new().unwrap();
        opal_fluent::install!(ui, texts());
        ui.window()
            .set_size(slint::LogicalSize::new(1400.0, 8000.0));
        ui.show().unwrap();
        let picker = picker(&ui, "#3f7fc8");
        let (at, size) = (picker.absolute_position(), picker.size());
        // Its drop-down button, at its right.
        click(
            ui.window(),
            slint::LogicalPosition::new(at.x + size.width - 16.0, at.y + size.height / 2.0),
        );
        // The flyout opens below the picker: 358 pixels tall, with the
        // eyedropper at its bottom left, inside 12 pixels of padding.
        let eyedropper = slint::LogicalPosition::new(
            at.x + 12.0 + 16.0,
            at.y + size.height + 4.0 + 358.0 - 28.0,
        );
        click(ui.window(), eyedropper);
        let red =
            slint::LogicalPosition::new(at.x + size.width + 8.0 + 12.0, at.y + size.height / 2.0);
        (ui, red)
    }

    /// The colour picker showing `hex`.
    fn picker(ui: &GalleryWindow, hex: &str) -> ElementHandle {
        ElementHandle::find_by_accessible_label(ui, &format!("Colour: {hex}"))
            .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
            .unwrap_or_else(|| panic!("a colour picker showing {hex}"))
    }

    /// The colour picker's eyedropper: the flyout closes while the app
    /// follows the pointer, the picker shows the colour under it, and a
    /// click takes it.
    #[test]
    fn the_eyedropper_takes_a_colour_from_the_app() {
        let (ui, red) = sampling();
        let window = ui.window();
        window.dispatch_event(slint::platform::WindowEvent::PointerMoved { position: red });
        picker(&ui, "#c42b1c");
        click(window, red);
        // The flyout is open again; a click beside it keeps the colour.
        click(window, slint::LogicalPosition::new(1390.0, 10.0));
        picker(&ui, "#c42b1c");
    }

    /// Escape while sampling puts the colour back as it was.
    #[test]
    fn escape_stops_the_eyedropper() {
        let (ui, red) = sampling();
        let window = ui.window();
        window.dispatch_event(slint::platform::WindowEvent::PointerMoved { position: red });
        picker(&ui, "#c42b1c");
        window.dispatch_event(slint::platform::WindowEvent::KeyPressed {
            text: slint::platform::Key::Escape.into(),
        });
        window.dispatch_event(slint::platform::WindowEvent::KeyReleased {
            text: slint::platform::Key::Escape.into(),
        });
        picker(&ui, "#3f7fc8");
        // Sampling has stopped: the pointer no longer changes the colour.
        window.dispatch_event(slint::platform::WindowEvent::PointerMoved { position: red });
        picker(&ui, "#3f7fc8");
    }

    /// Presses and lets go of `key` (a character or a `Key`) in the window.
    fn press(window: &slint::Window, key: impl Into<slint::SharedString>) {
        let text = key.into();
        window.dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.clone() });
        window.dispatch_event(slint::platform::WindowEvent::KeyReleased { text });
    }

    /// The gallery, tall enough that every control is in the window, and
    /// the combo box screen readers know as `label`.
    fn combo_box(label: &str) -> (GalleryWindow, ElementHandle) {
        i_slint_backend_testing::init_no_event_loop();
        let ui = GalleryWindow::new().unwrap();
        opal_fluent::install!(ui, texts());
        ui.window()
            .set_size(slint::LogicalSize::new(1400.0, 8000.0));
        ui.show().unwrap();
        let combo = ElementHandle::find_by_accessible_label(&ui, label)
            .find(|e| e.accessible_role() == Some(AccessibleRole::Combobox))
            .unwrap_or_else(|| panic!("the {label} combo box"));
        (ui, combo)
    }

    fn value(combo: &ElementHandle) -> String {
        combo.accessible_value().unwrap_or_default().to_string()
    }

    /// While a combo box is closed, Up and Down change its choice and a
    /// letter chooses the next choice starting with it; `selected` runs
    /// only when the choice changes.
    #[test]
    fn a_closed_combo_box_chooses_with_keys() {
        let (ui, combo) = combo_box("Appearance");
        let window = ui.window();
        assert_eq!(value(&combo), "Use system setting");
        // A click opens the list and Escape closes it, leaving the
        // keyboard with the combo box.
        combo.mock_single_click(PointerEventButton::Left);
        assert_eq!(combo.accessible_expanded(), Some(true));
        press(window, slint::platform::Key::Escape);
        assert_eq!(combo.accessible_expanded(), Some(false));
        assert_eq!(ui.get_combo_changes(), 0, "closing chooses nothing");

        press(window, slint::platform::Key::DownArrow);
        assert_eq!(value(&combo), "Light");
        press(window, slint::platform::Key::DownArrow);
        assert_eq!(value(&combo), "Dark");
        assert_eq!(ui.get_combo_changes(), 2);
        press(window, slint::platform::Key::DownArrow);
        assert_eq!(value(&combo), "Dark", "stays on the last choice");
        assert_eq!(ui.get_combo_changes(), 2, "no change, no selected");
        press(window, slint::platform::Key::UpArrow);
        assert_eq!(value(&combo), "Light");
        assert_eq!(ui.get_combo_changes(), 3);
        press(window, "u");
        assert_eq!(value(&combo), "Use system setting");
        assert_eq!(ui.get_combo_changes(), 4);
        press(window, "U");
        assert_eq!(ui.get_combo_changes(), 4, "the same choice again");
        press(window, "x");
        assert_eq!(value(&combo), "Use system setting", "nothing starts with x");
        assert_eq!(
            combo.accessible_expanded(),
            Some(false),
            "arrows and letters leave it closed"
        );

        // Choosing the current choice from the list changes nothing.
        press(window, slint::platform::Key::Return);
        assert_eq!(combo.accessible_expanded(), Some(true));
        press(window, slint::platform::Key::Return);
        assert_eq!(combo.accessible_expanded(), Some(false));
        assert_eq!(ui.get_combo_changes(), 4);
    }

    /// A long list: End and Home jump, letters go to the next choice
    /// starting with them, round to the start, and Return chooses.
    #[test]
    fn a_long_combo_box_list_moves_with_keys() {
        let (ui, combo) = combo_box("Language");
        let window = ui.window();
        assert_eq!(value(&combo), "English");
        // A screen reader's expand action opens the list, with the
        // keyboard in it.
        combo.invoke_accessible_expand_action();
        assert_eq!(combo.accessible_expanded(), Some(true));
        press(window, slint::platform::Key::End);
        press(window, slint::platform::Key::Return);
        assert_eq!(value(&combo), "Zulu");
        assert_eq!(ui.get_combo_changes(), 1);

        press(window, slint::platform::Key::F4);
        press(window, slint::platform::Key::Home);
        press(window, "w");
        press(window, slint::platform::Key::Return);
        assert_eq!(value(&combo), "Welsh");

        // Two presses of a letter move on to the second choice with it,
        // and from the last one round to the first.
        press(window, " ");
        press(window, "y");
        press(window, "y");
        press(window, "y");
        press(window, slint::platform::Key::Return);
        assert_eq!(value(&combo), "Yiddish");
        assert_eq!(ui.get_combo_changes(), 3);
    }

    /// A combo box that's off doesn't open, and one with nothing chosen
    /// shows its placeholder until a choice is made.
    #[test]
    fn combo_box_placeholder_and_disabled() {
        let (ui, off) = combo_box("Disabled");
        off.mock_single_click(PointerEventButton::Left);
        assert_eq!(off.accessible_expanded(), Some(false));
        let day = ElementHandle::find_by_accessible_label(&ui, "First day")
            .find(|e| e.accessible_role() == Some(AccessibleRole::Combobox))
            .expect("the First day combo box");
        assert_eq!(value(&day), "");
        assert_eq!(
            day.accessible_placeholder_text().as_deref(),
            Some("Choose a day")
        );
        day.mock_single_click(PointerEventButton::Left);
        press(ui.window(), slint::platform::Key::DownArrow);
        press(ui.window(), slint::platform::Key::Return);
        assert_eq!(value(&day), "Sunday");
    }

    /// The template field's value, as screen readers hear it.
    fn template(ui: &GalleryWindow) -> String {
        ElementHandle::find_by_accessible_label(ui, "File name")
            .find(|e| e.accessible_role() == Some(AccessibleRole::TextInput))
            .and_then(|e| e.accessible_value())
            .map(|value| value.to_string())
            .expect("the template field")
    }

    /// A value goes at the end of a template that hasn't had the cursor,
    /// after a space, then at the cursor, which is left after it.
    #[test]
    fn values_go_in_at_the_cursor() {
        i_slint_backend_testing::init_no_event_loop();
        let ui = GalleryWindow::new().unwrap();
        opal_fluent::install!(ui, texts());
        opal_fluent::install_templates!(ui);
        ui.window()
            .set_size(slint::LogicalSize::new(1400.0, 8000.0));
        ui.show().unwrap();
        assert_eq!(template(&ui), "{date} {title}");
        let add = ElementHandle::find_by_accessible_label(&ui, "Add author")
            .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
            .expect("the Add author button");
        add.invoke_accessible_default_action();
        assert_eq!(template(&ui), "{date} {title} {author}");
        add.invoke_accessible_default_action();
        assert_eq!(template(&ui), "{date} {title} {author}{author}");
    }

    /// The gallery with the Letter field text box holding `letter`, the
    /// cursor at its end.
    fn letter(letter: &str) -> (GalleryWindow, ElementHandle) {
        i_slint_backend_testing::init_no_event_loop();
        let ui = GalleryWindow::new().unwrap();
        opal_fluent::install!(ui, texts());
        ui.window()
            .set_size(slint::LogicalSize::new(1400.0, 8000.0));
        ui.show().unwrap();
        ui.set_letter(letter.into());
        settle();
        let field = ElementHandle::find_by_accessible_label(&ui, "Letter")
            .find(|e| e.accessible_role() == Some(AccessibleRole::TextInput))
            .expect("the Letter text");
        settle();
        field.mock_single_click(PointerEventButton::Left);
        press(ui.window(), slint::platform::Key::End);
        settle();
        (ui, field)
    }

    /// Presses `key` while `held` is down.
    fn with(window: &slint::Window, held: slint::platform::Key, key: &str) {
        let held = slint::SharedString::from(held);
        window.dispatch_event(slint::platform::WindowEvent::KeyPressed { text: held.clone() });
        press(window, key);
        window.dispatch_event(slint::platform::WindowEvent::KeyReleased { text: held });
    }

    /// Types `text` a character at a time.
    fn type_in(window: &slint::Window, text: &str) {
        for c in text.chars() {
            press(window, c.to_string());
        }
    }

    /// Lets the field text box's pending typing happen.
    fn settle() {
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(5));
    }

    fn heard(field: &ElementHandle) -> String {
        field.accessible_value().unwrap_or_default().to_string()
    }

    /// A pill in the text is one piece: Backspace and Delete take it out
    /// whole, the arrows step over it, and Undo puts it back.
    #[test]
    fn a_pill_in_the_text_is_one_piece() {
        use slint::platform::Key;
        let (ui, field) = letter("Hi {name}");
        assert_eq!(heard(&field), "Hi Name");
        press(ui.window(), Key::Backspace);
        settle();
        assert_eq!(ui.get_letter(), "Hi ");
        with(ui.window(), Key::Control, "z");
        settle();
        assert_eq!(ui.get_letter(), "Hi {name}");

        press(ui.window(), Key::End);
        press(ui.window(), Key::LeftArrow);
        type_in(ui.window(), "X");
        settle();
        assert_eq!(ui.get_letter(), "Hi X{name}");
        press(ui.window(), Key::Delete);
        settle();
        assert_eq!(ui.get_letter(), "Hi X");
    }

    /// A code typed or pasted in becomes a pill; copying puts pills on
    /// the clipboard as codes. Undo takes a typed code's pill back to
    /// the code, and goes on from there.
    #[test]
    fn codes_become_pills() {
        use slint::platform::Key;
        let (ui, field) = letter("Dear ");
        type_in(ui.window(), "{name}");
        settle();
        assert_eq!(ui.get_letter(), "Dear {name}");
        assert_eq!(heard(&field), "Dear Name");
        with(ui.window(), Key::Control, "z");
        settle();
        assert_eq!(heard(&field), "Dear {name}", "back to the code");
        with(ui.window(), Key::Control, "y");
        settle();
        assert_eq!(heard(&field), "Dear Name", "and the pill again");
        with(ui.window(), Key::Control, "z");
        with(ui.window(), Key::Control, "z");
        settle();
        assert_eq!(ui.get_letter(), "Dear ", "then the typing");
        type_in(ui.window(), "{name}");
        settle();

        with(ui.window(), Key::Control, "a");
        with(ui.window(), Key::Control, "c");
        press(ui.window(), Key::RightArrow);
        // ⌘V, still held while the paste goes in.
        let control = slint::SharedString::from(Key::Control);
        ui.window()
            .dispatch_event(slint::platform::WindowEvent::KeyPressed {
                text: control.clone(),
            });
        press(ui.window(), "v");
        settle();
        ui.window()
            .dispatch_event(slint::platform::WindowEvent::KeyReleased { text: control });
        assert_eq!(ui.get_letter(), "Dear {name}Dear {name}");
        assert_eq!(heard(&field), "Dear NameDear Name");
    }

    /// A click on a pill in the text selects it, so typing replaces it.
    #[test]
    fn a_click_selects_a_pill() {
        let (ui, _) = letter("Hi {name}!");
        let pill = ElementHandle::find_by_element_id(&ui, "InlinePill::pill")
            .next()
            .expect("the pill");
        pill.mock_single_click(PointerEventButton::Left);
        type_in(ui.window(), "you");
        settle();
        assert_eq!(ui.get_letter(), "Hi you!");
    }

    /// A pill under a box that hasn't had the cursor puts its field at
    /// the end, after a space.
    #[test]
    fn a_pill_goes_at_the_end_at_first() {
        i_slint_backend_testing::init_no_event_loop();
        let ui = GalleryWindow::new().unwrap();
        opal_fluent::install!(ui, texts());
        ui.window()
            .set_size(slint::LogicalSize::new(1400.0, 8000.0));
        ui.show().unwrap();
        let date = ElementHandle::find_by_accessible_label(&ui, "Date")
            .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
            .expect("the Date pill");
        date.invoke_accessible_default_action();
        settle();
        assert_eq!(ui.get_letter(), "Dear {name},\nSent {date} {date}");
    }

    /// A point in the text box finds the place between characters
    /// nearest it, and beside a pill rather than inside it: where a
    /// dragged field goes.
    #[test]
    fn a_point_finds_its_place_in_the_text() {
        let (ui, _) = letter("Ab\nCd {name}");
        // Left of everything: the start. Far right of the first line: its
        // end, before the line break. Below everything: the end.
        assert_eq!(ui.invoke_letter_offset_at(0.0, 8.0), 0);
        assert_eq!(ui.invoke_letter_offset_at(600.0, 12.0), 2);
        let end = ui.invoke_letter_offset_at(600.0, 60.0);
        let pill = ElementHandle::find_by_element_id(&ui, "InlinePill::pill")
            .next()
            .expect("the pill");
        let (place, size) = (pill.absolute_position(), pill.size());
        let field = ElementHandle::find_by_element_id(&ui, "GalleryWindow::letter-box")
            .next()
            .expect("the letter box")
            .absolute_position();
        let y = place.y - field.y + size.height / 2.0;
        // On the pill's left part: before it; on its right part: after it.
        let before = ui.invoke_letter_offset_at(place.x - field.x + 4.0, y);
        let after = ui.invoke_letter_offset_at(place.x - field.x + size.width - 4.0, y);
        assert_eq!(before, 6, "before the pill");
        assert_eq!(after, end, "after the pill, the end");
    }
}
