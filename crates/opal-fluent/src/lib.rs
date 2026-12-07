//! Fluent (`WinUI` 3) controls for Slint, shared by Opal and other apps.
//!
//! The controls are Slint files under `ui/`, used as a Slint library named
//! `opal-fluent`. An app adds this crate as a dependency and as a build
//! dependency, then compiles its interface with [`library_paths`]:
//!
//! ```rust,ignore
//! // build.rs
//! let config = slint_build::CompilerConfiguration::new()
//!     .with_library_paths(opal_fluent::library_paths());
//! slint_build::compile_with_config("ui/app.slint", config).unwrap();
//! ```
//!
//! and imports what it needs:
//!
//! ```slint,ignore
//! import { FluentTheme, TypeScale } from "@opal-fluent/theme.slint";
//! import { DialogFrame, InfoBar } from "@opal-fluent/widgets.slint";
//! ```
//!
//! The controls hold no words of their own: labels come in as properties,
//! and the few shared words (help tips, info bars, tags, the colour
//! picker) through globals the app fills with [`install!`], from its own
//! translations. Re-export those globals from the app's main `.slint` file
//! (`HelpTips`, `InfoBarText`, `TagTools`, `FontTools`, `ColourTools`,
//! `ParsedColour`, `GalleryTools`, `GalleryItem`) so Slint generates them.

use std::collections::HashMap;
use std::path::PathBuf;

/// The folder holding the library's `.slint` files.
#[must_use]
pub fn library_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui")
}

/// The library paths to give `slint_build`, naming this library
/// `opal-fluent`.
#[must_use]
pub fn library_paths() -> HashMap<String, PathBuf> {
    HashMap::from([("opal-fluent".to_owned(), library_path())])
}

/// The words the shared controls show or read out, in the app's language.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Texts {
    /// A help tip's button, read out ("Help").
    pub help_tip_button: String,
    /// A help tip's close button.
    pub help_tip_close: String,
    /// The close button at the top right of a dialog.
    pub dialog_close: String,
    /// An informational info bar, as read out ("Information").
    pub info_informational: String,
    /// A success info bar, as read out ("Success").
    pub info_success: String,
    /// A warning info bar, as read out ("Warning").
    pub info_warning: String,
    /// An error info bar, as read out ("Error").
    pub info_error: String,
    /// The tags field's add button.
    pub tags_add: String,
    /// Each tag's remove button.
    pub tags_remove: String,
    /// The colour picker's button, read out.
    pub colour_choose: String,
    /// The colour picker's shade square.
    pub colour_shade: String,
    /// The colour picker's hue slider.
    pub colour_hue: String,
    /// The colour picker's hex field.
    pub colour_hex: String,
    /// The colour picker's red field.
    pub colour_red: String,
    /// The colour picker's green field.
    pub colour_green: String,
    /// The colour picker's blue field.
    pub colour_blue: String,
    /// The colour picker's button that keeps the colour.
    pub colour_select: String,
    /// The colour picker's button that puts it back.
    pub colour_cancel: String,
    /// What an empty colour reads as ("None").
    pub colour_none: String,
    /// The heading over a picker's named colours, such as "Theme colours".
    pub colour_swatches: String,
    /// A time field's parts, read out: "hours", "minutes", "seconds" and
    /// "am or pm".
    pub time_hours: String,
    /// A time field's minutes, read out.
    pub time_minutes: String,
    /// A time field's seconds, read out.
    pub time_seconds: String,
    /// A time field's am or pm part, read out.
    pub time_period: String,
    /// An empty time field's parts, such as "hh", "mm" and "ss".
    pub time_hours_empty: String,
    /// An empty minutes part ("mm").
    pub time_minutes_empty: String,
    /// An empty seconds part ("ss").
    pub time_seconds_empty: String,
    /// A 12-hour clock's "am" and "pm".
    pub time_am: String,
    /// A 12-hour clock's "pm".
    pub time_pm: String,
    /// The time field's clock button, and its picker's buttons.
    pub time_open_picker: String,
    /// A time field's clear button ("Clear time").
    pub time_clear: String,
    /// The picker's button that keeps the time.
    pub time_accept: String,
    /// The picker's button that puts it back.
    pub time_cancel: String,
    /// A toggle switch's words beside it: "On" and "Off".
    pub toggle_on: String,
    /// A switched-off toggle's word.
    pub toggle_off: String,
}

/// Runs `f`, for [`install!`] without a guard of the app's own.
pub fn unguarded<R>(f: impl FnOnce() -> R) -> R {
    f()
}

/// Fills the shared controls' globals in one window: their words from a
/// [`Texts`], and the Rust helpers behind the tags field, the font picker
/// and the colour picker. Call it for each window, and again when the
/// language changes.
///
/// The app's generated globals and structs (`HelpTips`, `InfoBarText`,
/// `TagTools`, `FontTools`, `ColourTools`, `ParsedColour`, `GalleryTools`,
/// `GalleryItem`, `TimeFields` and `ToggleText`) must be in scope where it is called. A third argument names a function that runs each callback,
/// such as one that catches panics (`fn(impl FnOnce() -> R) -> R`).
#[macro_export]
macro_rules! install {
    ($window:expr, $texts:expr) => {
        $crate::install!($window, $texts, $crate::unguarded)
    };
    ($window:expr, $texts:expr, $guard:path) => {{
        use ::slint::ComponentHandle as _;
        use ::slint::Model as _;
        let window = &$window;
        let texts: &$crate::Texts = &$texts;
        let words = |text: &str| ::slint::SharedString::from(text);
        let names = |list: &::slint::ModelRc<::slint::SharedString>| {
            list.iter()
                .map(|name| name.to_string())
                .collect::<::std::vec::Vec<_>>()
        };
        let index = |found: ::std::option::Option<usize>| {
            found.and_then(|i| i32::try_from(i).ok()).unwrap_or(-1)
        };

        let tips = window.global::<HelpTips<'_>>();
        tips.set_button_label(words(&texts.help_tip_button));
        tips.set_close_label(words(&texts.help_tip_close));
        tips.set_dialog_close_label(words(&texts.dialog_close));

        let bars = window.global::<InfoBarText<'_>>();
        bars.set_informational(words(&texts.info_informational));
        bars.set_success(words(&texts.info_success));
        bars.set_warning(words(&texts.info_warning));
        bars.set_error(words(&texts.info_error));

        let tags = window.global::<TagTools<'_>>();
        let list = |items: ::std::vec::Vec<::std::string::String>| {
            ::slint::ModelRc::new(::slint::VecModel::from(
                items
                    .into_iter()
                    .map(::slint::SharedString::from)
                    .collect::<::std::vec::Vec<_>>(),
            ))
        };
        tags.on_split(move |text| $guard(|| list($crate::tags::split(&text))));
        tags.on_add(move |text, typed| $guard(|| $crate::tags::add(&text, &typed).into()));
        tags.on_remove(move |text, at| {
            $guard(|| {
                let at = usize::try_from(at).unwrap_or(usize::MAX);
                $crate::tags::remove(&text, at).into()
            })
        });
        tags.set_add_label(words(&texts.tags_add));
        tags.set_remove_label(words(&texts.tags_remove));

        let fonts = window.global::<FontTools<'_>>();
        fonts.on_closest(move |list, query| {
            $guard(|| index($crate::fonts::closest(&names(&list), &query)))
        });
        fonts.on_position(move |list, name| {
            $guard(|| index(names(&list).iter().position(|font| *font == name.as_str())))
        });

        let colours = window.global::<ColourTools<'_>>();
        colours.on_parse(|typed| {
            $guard(|| match $crate::colour::parse(&typed) {
                ::std::option::Option::Some((red, green, blue)) => ParsedColour {
                    ok: true,
                    colour: ::slint::Color::from_rgb_u8(red, green, blue),
                },
                ::std::option::Option::None => ParsedColour::default(),
            })
        });
        colours.set_choose_label(words(&texts.colour_choose));
        colours.set_shade_label(words(&texts.colour_shade));
        colours.set_hue_label(words(&texts.colour_hue));
        colours.set_hex_label(words(&texts.colour_hex));
        colours.set_red_label(words(&texts.colour_red));
        colours.set_green_label(words(&texts.colour_green));
        colours.set_blue_label(words(&texts.colour_blue));
        colours.set_select_text(words(&texts.colour_select));
        colours.set_cancel_text(words(&texts.colour_cancel));
        colours.set_none_text(words(&texts.colour_none));
        colours.set_swatches_label(words(&texts.colour_swatches));

        let times = window.global::<TimeFields<'_>>();
        times.set_hours(words(&texts.time_hours));
        times.set_minutes(words(&texts.time_minutes));
        times.set_seconds(words(&texts.time_seconds));
        times.set_period(words(&texts.time_period));
        times.set_hours_empty(words(&texts.time_hours_empty));
        times.set_minutes_empty(words(&texts.time_minutes_empty));
        times.set_seconds_empty(words(&texts.time_seconds_empty));
        times.set_am(words(&texts.time_am));
        times.set_pm(words(&texts.time_pm));
        times.set_open_picker(words(&texts.time_open_picker));
        times.set_clear(words(&texts.time_clear));
        times.set_accept(words(&texts.time_accept));
        times.set_cancel(words(&texts.time_cancel));
        times.set_twelve_hour($crate::clock::twelve_hour());

        let toggles = window.global::<ToggleText<'_>>();
        toggles.set_on(words(&texts.toggle_on));
        toggles.set_off(words(&texts.toggle_off));

        let galleries = window.global::<GalleryTools<'_>>();
        galleries.on_filter(move |items, query| {
            $guard(|| {
                let mut found: ::std::vec::Vec<GalleryItem> = items.iter().collect();
                let mut slots = ::std::collections::HashMap::<i32, i32>::new();
                for item in &mut found {
                    item.shown = $crate::gallery::matches(&item.name, &query);
                    let slot = slots.entry(item.group).or_insert(0);
                    item.slot = if item.shown { *slot } else { -1 };
                    *slot += i32::from(item.shown);
                }
                ::slint::ModelRc::new(::slint::VecModel::from(found))
            })
        });
        galleries.on_shown_count(move |items, group| {
            $guard(|| {
                let count = items
                    .iter()
                    .filter(|item| item.shown && (group < 0 || item.group == group))
                    .count();
                index(::std::option::Option::Some(count))
            })
        });
    }};
}

/// A list of tags kept as text with commas between them, as the tags field
/// holds it.
pub mod tags {
    /// Each tag once (ignoring case), with runs of spaces made one and
    /// empty tags left out, in the order first given.
    pub fn normalise<I, S>(tags: I) -> Vec<String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut kept: Vec<String> = Vec::new();
        for tag in tags {
            let tag = tag
                .as_ref()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if !tag.is_empty() && !kept.iter().any(|k| k.to_lowercase() == tag.to_lowercase()) {
                kept.push(tag);
            }
        }
        kept
    }

    /// The tags in `text`.
    #[must_use]
    pub fn split(text: &str) -> Vec<String> {
        normalise(text.split(','))
    }

    /// `text` with `typed` added (several, if it has commas), each once.
    #[must_use]
    pub fn add(text: &str, typed: &str) -> String {
        let mut all = split(text);
        all.extend(split(typed));
        normalise(&all).join(", ")
    }

    /// `text` without the tag at `index` (unchanged if there is none).
    #[must_use]
    pub fn remove(text: &str, index: usize) -> String {
        let mut all = split(text);
        if index < all.len() {
            all.remove(index);
        }
        all.join(", ")
    }
}

/// The system's clock.
pub mod clock {
    /// Whether the system shows times on a 12-hour clock with am and pm,
    /// read afresh on each call.
    #[must_use]
    pub fn twelve_hour() -> bool {
        system::twelve_hour()
    }

    #[cfg(target_os = "macos")]
    mod system {
        /// macOS: the user's own choice (System Settings › General ›
        /// Date & Time), else what the region's time format has.
        pub fn twelve_hour() -> bool {
            let read = |key: &str| {
                std::process::Command::new("defaults")
                    .args(["read", "-g", key])
                    .output()
                    .ok()
                    .filter(|out| out.status.success())
                    .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
            };
            if read("AppleICUForce24HourTime").as_deref() == Some("1") {
                return false;
            }
            if read("AppleICUForce12HourTime").as_deref() == Some("1") {
                return true;
            }
            read("AppleLocale").is_some_and(|locale| super::region_twelve_hour(&locale))
        }
    }

    #[cfg(target_os = "windows")]
    mod system {
        /// Windows: the short time format the user has set (`h` for a
        /// 12-hour clock, `H` for 24).
        pub fn twelve_hour() -> bool {
            std::process::Command::new("reg")
                .args([
                    "query",
                    r"HKCU\Control Panel\International",
                    "/v",
                    "sShortTime",
                ])
                .output()
                .ok()
                .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
                .and_then(|text| {
                    text.lines()
                        .find(|line| line.contains("sShortTime"))
                        .and_then(|line| line.split_whitespace().last().map(str::to_owned))
                })
                .is_some_and(|format| format.contains('h') && !format.contains('H'))
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    mod system {
        /// Linux and the rest: the region in `LC_TIME` (or `LC_ALL`,
        /// `LANG`).
        pub fn twelve_hour() -> bool {
            ["LC_ALL", "LC_TIME", "LANG"]
                .iter()
                .find_map(|key| std::env::var(key).ok().filter(|v| !v.is_empty()))
                .is_some_and(|locale| super::region_twelve_hour(&locale))
        }
    }

    /// Whether a locale such as `en_US` or `en-AU.UTF-8` writes times on a
    /// 12-hour clock: by its region, as CLDR has it.
    #[must_use]
    pub fn region_twelve_hour(locale: &str) -> bool {
        const TWELVE: [&str; 20] = [
            "US", "AU", "NZ", "CA", "IN", "PH", "EG", "SA", "PK", "BD", "MY", "CO", "MX", "SV",
            "HN", "NI", "JO", "IQ", "KW", "AE",
        ];
        let locale = locale.split(['.', '@']).next().unwrap_or(locale);
        let mut parts = locale.split(['_', '-']);
        let language = parts.next().unwrap_or("").to_ascii_lowercase();
        let region = parts
            .find(|part| part.len() == 2 && part.chars().all(|c| c.is_ascii_alphabetic()))
            .map_or_else(String::new, str::to_ascii_uppercase);
        if region.is_empty() {
            return language == "en";
        }
        TWELVE.contains(&region.as_str())
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn regions_pick_their_clock() {
            assert!(super::region_twelve_hour("en_AU"));
            assert!(super::region_twelve_hour("en-US.UTF-8"));
            assert!(!super::region_twelve_hour("en_GB"));
            assert!(!super::region_twelve_hour("de_DE.UTF-8"));
        }
    }
}

/// Searching a gallery's choices.
pub mod gallery {
    /// Whether a choice named `name` is shown while `query` is typed: an
    /// empty query shows every choice, otherwise those whose name
    /// contains it (ignoring case and spaces at the ends).
    #[must_use]
    pub fn matches(name: &str, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        query.is_empty() || name.to_lowercase().contains(&query)
    }
}

/// Finding a font by name, as the font picker does while typing.
pub mod fonts {
    /// The place in `fonts` of the font nearest `query`: the first whose
    /// name starts with it, else the first with a word starting with it,
    /// else the first containing it (ignoring case and spaces at the ends),
    /// else the first that comes after it in alphabetical order (the last
    /// when none does). `None` for an empty list.
    #[must_use]
    pub fn closest<S: AsRef<str>>(fonts: &[S], query: &str) -> Option<usize> {
        let query = query.trim().to_lowercase();
        let names: Vec<String> = fonts
            .iter()
            .map(|name| name.as_ref().to_lowercase())
            .collect();
        let first = |test: &dyn Fn(&str) -> bool| names.iter().position(|name| test(name));
        first(&|name| name.starts_with(&query))
            .or_else(|| {
                first(&|name| {
                    name.split([' ', '-', '_'])
                        .any(|word| word.starts_with(&query))
                })
            })
            .or_else(|| first(&|name| name.contains(&query)))
            .or_else(|| first(&|name| name > query.as_str()))
            .or_else(|| names.len().checked_sub(1))
    }
}

/// Reading a colour typed as hex.
pub mod colour {
    /// The red, green and blue in `#rrggbb` (or `rrggbb`). With an alpha
    /// (`#rrggbbaa`), the colour alone. `None` when it isn't a colour.
    #[must_use]
    pub fn parse(text: &str) -> Option<(u8, u8, u8)> {
        let text = text.trim();
        let hex = text.strip_prefix('#').unwrap_or(text);
        if !hex.is_ascii() || (hex.len() != 6 && hex.len() != 8) {
            return None;
        }
        let part = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok();
        Some((part(0)?, part(2)?, part(4)?))
    }
}

#[cfg(test)]
mod tests {
    use super::{colour, fonts, tags};

    #[test]
    fn nearest_font() {
        let list = ["Arial", "Avenir", "Georgia", "Noto Sans", "Open Sans"];
        assert_eq!(fonts::closest(&list, "geo"), Some(2));
        assert_eq!(fonts::closest(&list, " SANS "), Some(3));
        assert_eq!(fonts::closest(&list, "oto"), Some(3));
        // Not a font: where it would be.
        assert_eq!(fonts::closest(&list, "Helvetica"), Some(3));
        assert_eq!(fonts::closest(&list, "zzz"), Some(4));
        assert_eq!(fonts::closest::<&str>(&[], "a"), None);
    }

    #[test]
    fn tags_are_kept_once() {
        assert_eq!(
            tags::split(" Travel ,  travel, Day  trips,,"),
            ["Travel", "Day trips"]
        );
        assert_eq!(
            tags::add("Travel", "food, travel, Maps"),
            "Travel, food, Maps"
        );
        assert_eq!(tags::remove("Travel, Food", 0), "Food");
        assert_eq!(tags::remove("Travel, Food", 5), "Travel, Food");
    }

    #[test]
    fn gallery_search() {
        assert!(super::gallery::matches("Fade through black", ""));
        assert!(super::gallery::matches("Fade through black", " BLACK "));
        assert!(!super::gallery::matches("Push", "fade"));
    }

    #[test]
    fn colours_read_as_hex() {
        assert_eq!(colour::parse("#FF8000"), Some((255, 128, 0)));
        assert_eq!(colour::parse(" ff800080 "), Some((255, 128, 0)));
        assert_eq!(colour::parse("#f80"), None);
        assert_eq!(colour::parse("#ggg000"), None);
        assert_eq!(colour::parse("#ß0000"), None);
    }
}
