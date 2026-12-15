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
//! (`HelpTips`, `InfoBarText`, `TagTools`, `ComboTools`, `FieldTextTools`,
//! `ColourTools`, `ParsedColour`, `GalleryTools`, `GalleryItem`) so Slint
//! generates them.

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
/// [`Texts`], and the Rust helpers behind the tags field, the `ComboBox` (and font picker),
/// the field text box and the colour picker. Call it for each window, and again when the
/// language changes.
///
/// The app's generated globals and structs (`HelpTips`, `InfoBarText`,
/// `TagTools`, `ComboTools`, `FieldTextTools`, `FieldRun`, `FieldEdit`, `TemplateToken`, `ColourTools`, `ParsedColour`, `GalleryTools`,
/// `GalleryItem`, `Menus`, `MenuChoice`, `TimeFields` and `ToggleText`) must be in scope where it is called. A third argument names a function that runs each callback,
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

        let combos = window.global::<ComboTools<'_>>();
        combos.on_matching(move |list, typed| {
            $guard(|| index($crate::combo::matching(&names(&list), &typed)))
        });
        combos.on_nearest(move |list, typed| {
            $guard(|| index($crate::combo::nearest(&names(&list), &typed)))
        });
        combos.on_position(move |list, name| {
            $guard(|| index(names(&list).iter().position(|item| *item == name.as_str())))
        });
        combos.on_byte_offset(|text, characters| {
            $guard(|| {
                let characters = usize::try_from(characters).unwrap_or(0);
                let at = $crate::combo::byte_offset(&text, characters);
                i32::try_from(at).unwrap_or(i32::MAX)
            })
        });

        // Types `text` into what has the keyboard, as if typed (empty
        // `text`: Backspace, which deletes the selection).
        fn field_type(shown: &::slint::Window, text: ::slint::SharedString) {
            use ::slint::platform::WindowEvent;
            let text = if text.is_empty() {
                ::slint::SharedString::from(::slint::platform::Key::Backspace)
            } else {
                text
            };
            shown.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            shown.dispatch_event(WindowEvent::KeyReleased { text });
        }
        let field_texts = window.global::<FieldTextTools<'_>>();
        {
            let weak = ::slint::ComponentHandle::as_weak(window);
            field_texts.on_type_text(move |text| {
                $guard(|| {
                    if let ::std::option::Option::Some(window) = weak.upgrade() {
                        field_type(window.window(), text);
                    }
                })
            });
        }
        field_texts.on_appended(move |text, code| {
            $guard(|| $crate::fields::appended(&text, &code).into())
        });
        let drag =
            |code: ::slint::SharedString, label: ::slint::SharedString, owner: i32, from: i32| {
                let mut data = ::slint::DataTransfer::default();
                data.set_user_data(::std::rc::Rc::new($crate::fields::FieldDrag {
                    code: code.to_string(),
                    label: label.to_string(),
                    owner,
                    from,
                }));
                data
            };
        field_texts.on_drag_data(move |code, label| $guard(|| drag(code, label, 0, -1)));
        field_texts.on_moving_data(move |code, label, owner, from| {
            $guard(|| drag(code, label, owner, from))
        });
        fn field_drag(
            data: &::slint::DataTransfer,
        ) -> ::std::option::Option<$crate::fields::FieldDrag> {
            data.user_data()
                .and_then(|any| any.downcast_ref::<$crate::fields::FieldDrag>().cloned())
        }
        field_texts.on_code_of(move |data| {
            $guard(|| {
                field_drag(&data)
                    .map(|field| field.code.into())
                    .unwrap_or_default()
            })
        });
        field_texts.on_moved_from(move |data, owner| {
            $guard(|| {
                field_drag(&data)
                    .filter(|field| field.owner == owner && owner != 0)
                    .map_or(-1, |field| field.from)
            })
        });
        {
            let next = ::std::rc::Rc::new(::std::cell::Cell::new(0_i32));
            field_texts.on_new_owner(move || {
                $guard(|| {
                    next.set(next.get().wrapping_add(1).max(1));
                    next.get()
                })
            });
        }
        fn field_offset(at: i32) -> usize {
            usize::try_from(at).unwrap_or(0)
        }
        fn field_int(at: usize) -> i32 {
            i32::try_from(at).unwrap_or(i32::MAX)
        }
        fn field_keys(
            tokens: &::slint::ModelRc<TemplateToken>,
            cells: &::slint::ModelRc<i32>,
        ) -> ::std::vec::Vec<(::std::string::String, usize)> {
            tokens
                .iter()
                .enumerate()
                .map(|(at, token)| {
                    let count = cells.row_data(at).unwrap_or(1);
                    (token.key.to_string(), usize::try_from(count).unwrap_or(1))
                })
                .collect()
        }
        fn field_edit(edit: ::std::option::Option<$crate::fields::Edit>) -> FieldEdit {
            edit.map_or_else(FieldEdit::default, |edit| FieldEdit {
                ok: true,
                start: field_int(edit.start),
                end: field_int(edit.end),
                text: edit.text.into(),
            })
        }
        field_texts.on_shown(move |template, tokens, cells| {
            $guard(|| $crate::fields::shown(&template, &field_keys(&tokens, &cells)).into())
        });
        field_texts.on_template(move |shown| $guard(|| $crate::fields::template(&shown).into()));
        field_texts.on_readable(move |shown, tokens| {
            $guard(|| {
                let labels: ::std::vec::Vec<_> = tokens
                    .iter()
                    .map(|token| (token.key.to_string(), token.label.to_string()))
                    .collect();
                $crate::fields::readable(&shown, &labels).into()
            })
        });
        field_texts.on_runs(move |shown, tokens| {
            $guard(|| {
                let runs: ::std::vec::Vec<FieldRun> = $crate::fields::runs(&shown)
                    .into_iter()
                    .map(|run| FieldRun {
                        start: field_int(run.start),
                        end: field_int(run.end),
                        cells: field_int(run.cells),
                        label: tokens
                            .iter()
                            .find(|token| token.key.as_str() == run.key)
                            .map_or_else(|| run.key.clone().into(), |token| token.label),
                        key: run.key.into(),
                    })
                    .collect();
                ::slint::ModelRc::new(::slint::VecModel::from(runs))
            })
        });
        field_texts.on_with_cells(move |cells, at, count| {
            $guard(|| {
                let mut cells: ::std::vec::Vec<i32> = cells.iter().collect();
                let at = field_offset(at);
                if cells.len() <= at {
                    cells.resize(at + 1, 1);
                }
                cells[at] = count.max(1);
                ::slint::ModelRc::new(::slint::VecModel::from(cells))
            })
        });
        field_texts.on_middle(move |text, low, high| {
            $guard(|| {
                field_int($crate::fields::middle(
                    &text,
                    field_offset(low),
                    field_offset(high),
                ))
            })
        });
        field_texts.on_next(move |text, at| {
            $guard(|| field_int($crate::fields::next(&text, field_offset(at))))
        });
        field_texts.on_previous(move |text, at| {
            $guard(|| field_int($crate::fields::previous(&text, field_offset(at))))
        });
        field_texts.on_around(move |shown, at| {
            $guard(|| {
                let at = field_offset(at);
                field_edit(
                    $crate::fields::runs(&shown)
                        .into_iter()
                        .find(|run| run.start < at && at < run.end)
                        .map(|run| $crate::fields::Edit {
                            start: run.start,
                            end: run.end,
                            text: ::std::string::String::new(),
                        }),
                )
            })
        });
        field_texts.on_snap(move |shown, at| {
            $guard(|| field_int($crate::fields::snap(&shown, field_offset(at))))
        });
        field_texts.on_step(move |shown, at, forward| {
            $guard(|| {
                $crate::fields::beside(&shown, field_offset(at), forward)
                    .map_or(-1, |(start, end)| {
                        field_int(if forward { end } else { start })
                    })
            })
        });
        field_texts.on_copied(move |shown, anchor, cursor| {
            $guard(|| {
                $crate::fields::copied(&shown, field_offset(anchor), field_offset(cursor)).into()
            })
        });
        field_texts.on_moved(move |shown, from, to| {
            $guard(|| {
                field_edit($crate::fields::moved(
                    &shown,
                    field_offset(from),
                    field_offset(to),
                ))
            })
        });
        field_texts.on_difference(move |text, wanted| {
            $guard(|| field_edit($crate::fields::difference(&text, &wanted)))
        });
        // Last, once every helper is in: text boxes made before now work
        // their text out again.
        field_texts.set_installed(field_texts.get_installed().wrapping_add(1).max(1));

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
        let menus = window.global::<Menus<'_>>();
        let menu_items =
            |choices: &::slint::ModelRc<MenuChoice>| -> ::std::vec::Vec<$crate::menus::Item> {
                choices
                    .iter()
                    .map(|choice| $crate::menus::Item {
                        title: choice.text.to_string(),
                        choosable: !choice.disabled && !choice.separator,
                    })
                    .collect()
            };
        let menu_lines =
            |choices: &::slint::ModelRc<MenuChoice>| -> ::std::vec::Vec<$crate::menus::Line> {
                choices
                    .iter()
                    .map(|choice| $crate::menus::Line {
                        level: choice.level,
                        hidden: choice.hidden,
                        separator: choice.separator,
                    })
                    .collect()
            };
        let menu_parent = |parent: i32| usize::try_from(parent).ok();
        let menu_place = |at: usize| i32::try_from(at).unwrap_or(-1);
        let menu_pick = move |choices: &::slint::ModelRc<MenuChoice>, shown: &[(usize, bool)]| {
            let picked: ::std::vec::Vec<MenuChoice> = shown
                .iter()
                .filter_map(|&(at, submenu)| {
                    choices.row_data(at).map(|mut choice| {
                        choice.submenu = submenu;
                        choice.at = menu_place(at);
                        choice
                    })
                })
                .collect();
            ::slint::ModelRc::new(::slint::VecModel::from(picked))
        };
        {
            let weak = ::slint::ComponentHandle::as_weak(window);
            $crate::menus::watch_buttons(
                ::std::ptr::from_ref(window.window()) as usize,
                move |right, down| {
                    weak.upgrade()
                        .map(|window| {
                            let menus = window.global::<Menus<'_>>();
                            if right {
                                menus.set_right_down(down);
                            } else {
                                menus.set_left_down(down);
                            }
                            // A press handed on is over once its button is
                            // let go and the window has had the release.
                            if !down && menus.get_passing() {
                                let weak = ::slint::ComponentHandle::as_weak(&window);
                                ::slint::Timer::single_shot(
                                    ::std::time::Duration::ZERO,
                                    move || {
                                        if let ::std::option::Option::Some(window) = weak.upgrade()
                                        {
                                            window.global::<Menus<'_>>().set_passing(false);
                                        }
                                    },
                                );
                            }
                        })
                        .is_some()
                },
            );
        }
        {
            let weak = ::slint::ComponentHandle::as_weak(window);
            menus.on_pass_press(move |x, y, right| {
                let weak = weak.clone();
                // Once the menu has closed and this press is done with.
                ::slint::Timer::single_shot(::std::time::Duration::ZERO, move || {
                    $guard(|| {
                        let ::std::option::Option::Some(window) = weak.upgrade() else {
                            return;
                        };
                        let menus = window.global::<Menus<'_>>();
                        let held = if right {
                            menus.get_right_down()
                        } else {
                            menus.get_left_down()
                        };
                        menus.set_passing(true);
                        if right {
                            menus.set_right_down(true);
                        }
                        // The press again, for what is there: its release
                        // too when the button is no longer held, or the
                        // real release follows.
                        let position = ::slint::LogicalPosition::new(x, y);
                        let button = if right {
                            ::slint::platform::PointerEventButton::Right
                        } else {
                            ::slint::platform::PointerEventButton::Left
                        };
                        let shown = window.window();
                        shown.dispatch_event(::slint::platform::WindowEvent::PointerMoved {
                            position,
                        });
                        shown.dispatch_event(::slint::platform::WindowEvent::PointerPressed {
                            position,
                            button,
                        });
                        if !held {
                            shown.dispatch_event(::slint::platform::WindowEvent::PointerReleased {
                                position,
                                button,
                            });
                        }
                        if !held {
                            if right {
                                menus.set_right_down(false);
                            }
                            menus.set_passing(false);
                        }
                    });
                });
            });
        }
        menus.on_access_key(move |title| $guard(|| $crate::menus::access_key(&title).into()));
        menus.on_find(move |choices, letter, after| {
            $guard(|| {
                let after = usize::try_from(after).ok();
                $crate::menus::find(&menu_items(&choices), &letter, after)
                    .and_then(|at| i32::try_from(at + 1).ok())
                    .unwrap_or(0)
            })
        });
        menus.on_count(move |choices, letter| {
            $guard(|| {
                i32::try_from($crate::menus::count(&menu_items(&choices), &letter))
                    .unwrap_or(i32::MAX)
            })
        });
        menus.on_entries(move |choices, parent| {
            $guard(|| {
                let shown: ::std::vec::Vec<(usize, bool)> =
                    $crate::menus::children(&menu_lines(&choices), menu_parent(parent))
                        .into_iter()
                        .map(|shown| (shown.at, shown.submenu))
                        .collect();
                menu_pick(&choices, &shown)
            })
        });
        menus.on_run(move |choices, parent, slot| {
            $guard(|| {
                let slot = usize::try_from(slot).unwrap_or(usize::MAX);
                let shown: ::std::vec::Vec<(usize, bool)> =
                    $crate::menus::run(&menu_lines(&choices), menu_parent(parent), slot)
                        .into_iter()
                        .map(|at| (at, false))
                        .collect();
                menu_pick(&choices, &shown)
            })
        });
        menus.on_join(move |parts| {
            $guard(|| {
                let all: ::std::vec::Vec<MenuChoice> = parts
                    .iter()
                    .flat_map(|part| part.iter().collect::<::std::vec::Vec<_>>())
                    .collect();
                ::slint::ModelRc::new(::slint::VecModel::from(all))
            })
        });
        menus.on_list(move |texts, level, id| {
            $guard(|| {
                let all: ::std::vec::Vec<MenuChoice> = texts
                    .iter()
                    .enumerate()
                    .map(|(at, text)| MenuChoice {
                        id: ::std::format!("{id}{at}").into(),
                        text,
                        level,
                        ..::std::default::Default::default()
                    })
                    .collect();
                ::slint::ModelRc::new(::slint::VecModel::from(all))
            })
        });
        menus.on_ticked_list(move |texts, ticked, level, id| {
            $guard(|| {
                let all: ::std::vec::Vec<MenuChoice> = texts
                    .iter()
                    .enumerate()
                    .map(|(at, text)| MenuChoice {
                        id: ::std::format!("{id}{at}").into(),
                        text,
                        level,
                        checkable: true,
                        checked: usize::try_from(ticked).is_ok_and(|ticked| ticked == at),
                        ..::std::default::Default::default()
                    })
                    .collect();
                ::slint::ModelRc::new(::slint::VecModel::from(all))
            })
        });
        menus.on_submenu(move |choices, parent, slot| {
            $guard(|| {
                let slot = usize::try_from(slot).unwrap_or(usize::MAX);
                let shown: ::std::vec::Vec<(usize, bool)> =
                    $crate::menus::head(&menu_lines(&choices), menu_parent(parent), slot)
                        .into_iter()
                        .map(|at| (at, true))
                        .collect();
                menu_pick(&choices, &shown)
            })
        });
        menus.on_head(move |choices, parent, slot| {
            $guard(|| {
                let slot = usize::try_from(slot).unwrap_or(usize::MAX);
                $crate::menus::head(&menu_lines(&choices), menu_parent(parent), slot)
                    .map_or(-1, menu_place)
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

/// Fills `TemplateTools`, which a `TemplateField` reads its template and
/// puts values in with, in one window. Call it once for each window that
/// has a `TemplateField`; it holds no words, so a change of language
/// needs nothing.
///
/// The app's generated `TemplateTools`, `TemplateLine`, `TokenPart` and
/// `TemplateEdit` must be in scope where it is called: re-export them
/// from the app's main `.slint` file. A second argument names a function
/// that runs each callback, as for [`install!`].
#[macro_export]
macro_rules! install_templates {
    ($window:expr) => {
        $crate::install_templates!($window, $crate::unguarded)
    };
    ($window:expr, $guard:path) => {{
        use ::slint::ComponentHandle as _;
        use ::slint::Model as _;
        let tools = $window.global::<TemplateTools<'_>>();
        tools.on_lines(move |text, tokens| {
            $guard(|| {
                let tokens: ::std::vec::Vec<(::std::string::String, ::std::string::String)> =
                    tokens
                        .iter()
                        .map(|token| (token.key.to_string(), token.label.to_string()))
                        .collect();
                let lines: ::std::vec::Vec<TemplateLine> = $crate::template::lines(&text, |key| {
                    tokens
                        .iter()
                        .find(|(k, _)| k == key)
                        .map(|(_, label)| label.clone())
                })
                .into_iter()
                .map(|line| TemplateLine {
                    parts: ::slint::ModelRc::new(::slint::VecModel::from(
                        line.into_iter()
                            .map(|part| TokenPart {
                                text: part.text.into(),
                                token: part.token,
                            })
                            .collect::<::std::vec::Vec<_>>(),
                    )),
                })
                .collect();
                ::slint::ModelRc::new(::slint::VecModel::from(lines))
            })
        });
        tools.on_inserted(move |text, at, key| {
            $guard(|| {
                let (text, caret) =
                    $crate::template::inserted(&text, usize::try_from(at).ok(), &key);
                TemplateEdit {
                    text: text.into(),
                    caret: i32::try_from(caret).unwrap_or(i32::MAX),
                }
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

/// Access keys in menus, as Windows finds them for items without one of
/// their own: the first letter or digit of an item's title.
pub mod menus {
    /// A menu item, as far as access keys go.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Item {
        /// What the item says.
        pub title: String,
        /// Whether it can be chosen (not a separator, not turned off).
        pub choosable: bool,
    }

    /// The letter or digit that chooses an item titled `title`, in
    /// capitals, as its key tip shows it: the first one in the title.
    /// Empty when there is none.
    #[must_use]
    pub fn access_key(title: &str) -> String {
        title
            .chars()
            .find(|c| c.is_alphanumeric())
            .map_or_default(|c| c.to_uppercase().collect())
    }

    fn matches(item: &Item, letter: &str) -> bool {
        let letter = letter.to_lowercase();
        item.choosable
            && letter.chars().count() == 1
            && letter.chars().all(char::is_alphanumeric)
            && access_key(&item.title).to_lowercase() == letter
    }

    /// The next item after `after` (from the start when `None`), wrapping
    /// round, that `letter` chooses.
    #[must_use]
    pub fn find(items: &[Item], letter: &str, after: Option<usize>) -> Option<usize> {
        let count = items.len();
        let start = after.map_or(0, |at| at + 1);
        (0..count)
            .map(|step| (start + step) % count)
            .find(|&at| matches(&items[at], letter))
    }

    /// How many items `letter` chooses.
    #[must_use]
    pub fn count(items: &[Item], letter: &str) -> usize {
        items.iter().filter(|item| matches(item, letter)).count()
    }

    type Buttons = Box<dyn Fn(bool, bool) -> bool>;

    std::thread_local! {
        /// What tells each window's `Menus` a button went down or up, by
        /// the window's address.
        static BUTTONS: std::cell::RefCell<Vec<(usize, Buttons)>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }

    /// Has `tell` called with each change to the right button (`true`) or
    /// the left, and whether it is down, in the window at `window` (the
    /// address of its `slint::Window`), from [`button`]. `tell` returns
    /// false once the window is gone. `install!` does this for each window.
    pub fn watch_buttons(window: usize, tell: impl Fn(bool, bool) -> bool + 'static) {
        BUTTONS.with_borrow_mut(|all| {
            all.retain(|(at, _)| *at != window);
            all.push((window, Box::new(tell)));
        });
    }

    /// Tells the window at `window` (the address of its `slint::Window`)
    /// that the right button (`right`) or the left went down or up. Call it
    /// before the window handles the press, so a menu opened by a
    /// right-click catches it before what is under it.
    pub fn button(window: usize, right: bool, down: bool) {
        BUTTONS.with_borrow_mut(|all| {
            all.retain(|(at, tell)| *at != window || tell(right, down));
        });
    }

    /// A line of a menu written as a list, as far as its shape goes: how
    /// deep it is (0 for the top, 1 inside the submenu of the line above
    /// it at 0, and so on), and whether it is left out or a divider.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Line {
        /// How deep the line is.
        pub level: i32,
        /// Left out of the menu for now.
        pub hidden: bool,
        /// A divider rather than an item.
        pub separator: bool,
    }

    /// A line shown in a menu: where it is in the list, and whether it
    /// opens a submenu.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Shown {
        /// Its place in the list.
        pub at: usize,
        /// It opens a submenu (it has lines under it that show).
        pub submenu: bool,
    }

    /// The lines shown directly in the menu that `parent` opens (the top
    /// menu for `None`), as Slint and Windows show them: no hidden lines,
    /// no line whose own lines are all hidden, and no divider at either
    /// end or straight after another.
    #[must_use]
    pub fn children(lines: &[Line], parent: Option<usize>) -> Vec<Shown> {
        let (start, level) = match parent {
            Some(at) if at < lines.len() => (at + 1, lines[at].level + 1),
            Some(_) => return Vec::new(),
            None => (0, 0),
        };
        let mut shown: Vec<Shown> = Vec::new();
        let mut at = start;
        while at < lines.len() && lines[at].level >= level {
            let line = lines[at];
            let mut end = at + 1;
            while end < lines.len() && lines[end].level > line.level {
                end += 1;
            }
            if line.level == level && !line.hidden {
                let below = &lines[at + 1..end];
                let written = below.iter().any(|l| l.level == level + 1);
                let submenu = written && !children(lines, Some(at)).is_empty();
                if line.separator {
                    if shown.last().is_some_and(|last| !lines[last.at].separator) {
                        shown.push(Shown { at, submenu: false });
                    }
                } else if submenu
                    || !written
                    || below.iter().any(|l| l.level == level + 1 && !l.hidden)
                {
                    // A submenu whose lines are all hidden is left out; one
                    // written with no lines at all is an item.
                    shown.push(Shown { at, submenu });
                }
            }
            at = end;
        }
        if shown.last().is_some_and(|last| lines[last.at].separator) {
            shown.pop();
        }
        shown
    }

    /// The `slot`th run of items between submenus in the menu that
    /// `parent` opens, for drawing with Slint's own menus, which can't
    /// mix items and submenus in one list: the items before the first
    /// submenu are run 0, those after it run 1, and so on.
    #[must_use]
    pub fn run(lines: &[Line], parent: Option<usize>, slot: usize) -> Vec<usize> {
        children(lines, parent)
            .split(|shown| shown.submenu)
            .nth(slot)
            .map_or_default(|items| items.iter().map(|shown| shown.at).collect())
    }

    /// The `slot`th submenu in the menu that `parent` opens, as its place
    /// in the list.
    #[must_use]
    pub fn head(lines: &[Line], parent: Option<usize>, slot: usize) -> Option<usize> {
        children(lines, parent)
            .into_iter()
            .filter(|shown| shown.submenu)
            .nth(slot)
            .map(|shown| shown.at)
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
        use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_SSHORTTIME};
        use windows::core::PCWSTR;

        /// Windows: the short time format the user has set (`h` for a
        /// 12-hour clock, `H` for 24). Asked of Windows directly: running
        /// a program to read it would flash a console window.
        pub fn twelve_hour() -> bool {
            let mut format = [0u16; 80];
            // SAFETY: a null name is the user's own locale; Windows writes
            // at most the buffer's length.
            #[allow(unsafe_code, reason = "a Win32 call")]
            let length =
                unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_SSHORTTIME, Some(&mut format)) };
            let format = usize::try_from(length)
                .ok()
                .and_then(|length| format.get(..length.saturating_sub(1)))
                .map_or_default(String::from_utf16_lossy);
            format.contains('h') && !format.contains('H')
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

/// Finding items by name, as the editable `ComboBox` (and the font picker
/// built on it) does while typing, the way Word's font box does.
pub mod combo {
    /// The place in `items` of the first whose name starts with `typed`,
    /// ignoring case. `None` when none does, or nothing is typed.
    #[must_use]
    pub fn matching<S: AsRef<str>>(items: &[S], typed: &str) -> Option<usize> {
        if typed.is_empty() {
            return None;
        }
        let typed = typed.to_lowercase();
        items
            .iter()
            .position(|item| item.as_ref().to_lowercase().starts_with(&typed))
    }

    /// Where `typed` would be in alphabetical order among `items`
    /// (ignoring case): the first that comes after it, else the last.
    /// `None` for an empty list.
    #[must_use]
    pub fn nearest<S: AsRef<str>>(items: &[S], typed: &str) -> Option<usize> {
        let typed = typed.to_lowercase();
        items
            .iter()
            .position(|item| item.as_ref().to_lowercase() > typed)
            .or_else(|| items.len().checked_sub(1))
    }

    /// Where the first `characters` characters of `text` end, in bytes:
    /// the end of `text` when it has fewer.
    #[must_use]
    pub fn byte_offset(text: &str, characters: usize) -> usize {
        text.char_indices()
            .nth(characters)
            .map_or(text.len(), |(at, _)| at)
    }
}

/// The field text box's pills: what a drag from one carries, and how a
/// field goes at the end of the text.
pub mod fields {
    /// What a drag from a field text box's pill carries: the field's code
    /// and the pill's words (for a drag's ghost).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct FieldDrag {
        /// What the pill puts in the text, such as `{name}`.
        pub code: String,
        /// The pill's words.
        pub label: String,
        /// The text box a pill in the text was dragged from (its
        /// `owner`), and where the pill starts in it; 0 and -1 for a pill
        /// from under a box.
        pub owner: i32,
        /// See `owner`.
        pub from: i32,
    }

    // A field text box keeps each field of its text as a run of blanks
    // as wide as the field's pill, which is drawn over them, so the text
    // box itself lays the text out, wraps it, and keeps the cursor,
    // selection and Undo. A run is cells of a no-break space with an
    // invisible tag character after it, which never break apart or wrap;
    // the first cell also carries the field's key, spelt in tag
    // characters, so the text can be read back as a template.

    /// A cell's space.
    const CELL: char = '\u{a0}';
    /// The tag character after each cell.
    const END: char = '\u{e007f}';

    /// `c` spelt as a tag character, for the keys that can be.
    fn tag(c: char) -> Option<char> {
        (' '..='~')
            .contains(&c)
            .then(|| char::from_u32(0xE0000 + u32::from(c)))
            .flatten()
    }

    /// The character a tag character spells.
    fn untag(c: char) -> Option<char> {
        let code = u32::from(c);
        (0xE0020..=0xE007E)
            .contains(&code)
            .then(|| char::from_u32(code - 0xE0000))
            .flatten()
    }

    /// A field's run in a text box's text.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Run {
        /// Where it starts and ends, in bytes.
        pub start: usize,
        /// See `start`.
        pub end: usize,
        /// The field's key: `name` for `{name}`.
        pub key: String,
        /// How many cells wide it is.
        pub cells: usize,
    }

    /// The run for the field `key`, `cells` wide (at least one), or
    /// nothing for a key that can't be spelt in tag characters.
    #[must_use]
    pub fn run(key: &str, cells: usize) -> Option<String> {
        if key.is_empty() {
            return None;
        }
        let mut out = String::from(CELL);
        for c in key.chars() {
            out.push(tag(c)?);
        }
        out.push(END);
        for _ in 1..cells.max(1) {
            out.push(CELL);
            out.push(END);
        }
        Some(out)
    }

    /// `template` as a text box holds it: each `{key}` of a field in
    /// `fields` (keys and their runs' widths in cells) as its run; any
    /// other braces as they are.
    #[must_use]
    pub fn shown(template: &str, fields: &[(String, usize)]) -> String {
        let mut out = String::with_capacity(template.len());
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            out.push_str(&rest[..open]);
            let after = &rest[open + 1..];
            let field = after.find('}').and_then(|close| {
                let key = &after[..close];
                let (_, cells) = fields.iter().find(|(known, _)| known == key)?;
                Some((close, run(key, *cells)?))
            });
            if let Some((close, run)) = field {
                out.push_str(&run);
                rest = &after[close + 1..];
            } else {
                out.push('{');
                rest = after;
            }
        }
        out.push_str(rest);
        out
    }

    /// The fields' runs in a text box's text, in order.
    #[must_use]
    pub fn runs(shown: &str) -> Vec<Run> {
        let chars: Vec<(usize, char)> = shown.char_indices().collect();
        let at = |i: usize| chars.get(i).map(|(_, c)| *c);
        let byte = |i: usize| chars.get(i).map_or(shown.len(), |(b, _)| *b);
        let mut out = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            if at(i) == Some(CELL) && at(i + 1).and_then(untag).is_some() {
                let start = byte(i);
                let mut key = String::new();
                let mut j = i + 1;
                while let Some(c) = at(j).and_then(untag) {
                    key.push(c);
                    j += 1;
                }
                if at(j) == Some(END) {
                    j += 1;
                }
                let mut cells = 1;
                while at(j) == Some(CELL) && at(j + 1) == Some(END) {
                    j += 2;
                    cells += 1;
                }
                out.push(Run {
                    start,
                    end: byte(j),
                    key,
                    cells,
                });
                i = j;
            } else {
                i += 1;
            }
        }
        out
    }

    /// A text box's text written out with `field` for each run (given
    /// its key), leaving out what is left of a run that was cut apart.
    fn written(shown: &str, field: impl Fn(&str) -> String) -> String {
        let mut out = String::with_capacity(shown.len());
        let mut from = 0;
        let write = |out: &mut String, part: &str| {
            let mut chars = part.chars().peekable();
            while let Some(c) = chars.next() {
                if c == CELL && chars.peek() == Some(&END) {
                    chars.next();
                } else if c != END && untag(c).is_none() {
                    out.push(c);
                }
            }
        };
        for run in runs(shown) {
            write(&mut out, &shown[from..run.start]);
            out.push_str(&field(&run.key));
            from = run.end;
        }
        write(&mut out, &shown[from..]);
        out
    }

    /// A text box's text as a template: each run as its `{key}`.
    #[must_use]
    pub fn template(shown: &str) -> String {
        written(shown, |key| format!("{{{key}}}"))
    }

    /// A text box's text for screen readers: each run as its field's
    /// words (`labels` gives them by key), or its key.
    #[must_use]
    pub fn readable(shown: &str, labels: &[(String, String)]) -> String {
        written(shown, |key| {
            labels
                .iter()
                .find(|(known, _)| known == key)
                .map_or_else(|| key.to_owned(), |(_, label)| label.clone())
        })
    }

    /// `at` (in bytes) rounded down to a character's start.
    fn floor(text: &str, at: usize) -> usize {
        let mut at = at.min(text.len());
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        at
    }

    /// The character start halfway from `low` to `high` (at least `low`,
    /// below `high` when `low` is).
    #[must_use]
    pub fn middle(text: &str, low: usize, high: usize) -> usize {
        floor(text, low + (high.saturating_sub(low)) / 2).max(floor(text, low))
    }

    /// The character start after `at` (the end at the end).
    #[must_use]
    pub fn next(text: &str, at: usize) -> usize {
        let at = floor(text, at);
        text[at..]
            .chars()
            .next()
            .map_or(text.len(), |c| at + c.len_utf8())
    }

    /// The character start before `at` (0 at the start).
    #[must_use]
    pub fn previous(text: &str, at: usize) -> usize {
        let at = floor(text, at);
        text[..at]
            .chars()
            .next_back()
            .map_or(0, |c| at - c.len_utf8())
    }

    /// Where the cursor goes for `at`: inside a run, to its nearer end.
    #[must_use]
    pub fn snap(shown: &str, at: usize) -> usize {
        let at = floor(shown, at);
        runs(shown)
            .into_iter()
            .find(|run| run.start < at && at < run.end)
            .map_or(at, |run| {
                if at - run.start <= run.end - at {
                    run.start
                } else {
                    run.end
                }
            })
    }

    /// The run beside the cursor at `at`: the one starting there
    /// (`forward`) or ending there.
    #[must_use]
    pub fn beside(shown: &str, at: usize, forward: bool) -> Option<(usize, usize)> {
        runs(shown)
            .into_iter()
            .find(|run| {
                if forward {
                    run.start == at
                } else {
                    run.end == at
                }
            })
            .map(|run| (run.start, run.end))
    }

    /// What copying from `anchor` to `cursor` puts on the clipboard: the
    /// selection as a template.
    #[must_use]
    pub fn copied(shown: &str, anchor: usize, cursor: usize) -> String {
        let (from, to) = (anchor.min(cursor), anchor.max(cursor));
        let (from, to) = (snap(shown, from), snap(shown, to));
        template(&shown[from..to])
    }

    /// A change to a text box's text: what goes from `start` to `end` (in
    /// bytes) in its place.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Edit {
        /// See the type.
        pub start: usize,
        /// See the type.
        pub end: usize,
        /// See the type.
        pub text: String,
    }

    /// Moving the run that starts at `from` to `to`, as one change, or
    /// nothing when it stays where it is.
    #[must_use]
    pub fn moved(shown: &str, from: usize, to: usize) -> Option<Edit> {
        let run = runs(shown).into_iter().find(|run| run.start == from)?;
        let to = snap(shown, to);
        let pill = &shown[run.start..run.end];
        if to < run.start {
            Some(Edit {
                start: to,
                end: run.end,
                text: format!("{pill}{}", &shown[to..run.start]),
            })
        } else if to > run.end {
            Some(Edit {
                start: run.start,
                end: to,
                text: format!("{}{pill}", &shown[run.end..to]),
            })
        } else {
            None
        }
    }

    /// The change that turns `text` into `wanted`: the part between what
    /// they start and end with alike. Nothing when they are the same.
    #[must_use]
    pub fn difference(text: &str, wanted: &str) -> Option<Edit> {
        if text == wanted {
            return None;
        }
        let start = text
            .char_indices()
            .zip(wanted.chars())
            .find(|((_, a), b)| a != b)
            .map_or(text.len().min(wanted.len()), |((at, _), _)| at);
        let tail: usize = text[start..]
            .chars()
            .rev()
            .zip(wanted[start..].chars().rev())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a.len_utf8())
            .sum();
        Some(Edit {
            start,
            end: text.len() - tail,
            text: wanted[start..wanted.len() - tail].to_owned(),
        })
    }

    /// `code` as it goes at the end of `text`: after a space, unless the
    /// text is empty or already ends in white space.
    #[must_use]
    pub fn appended(text: &str, code: &str) -> String {
        if text.is_empty() || text.ends_with(char::is_whitespace) {
            code.to_owned()
        } else {
            format!(" {code}")
        }
    }
}

/// Dates as the `DateField` and `Calendar` hold them: days since 1 January
/// 1970 (negative before it), on the proleptic Gregorian calendar.
pub mod dates {
    /// The day `year`-`month`-`day` falls on, in days since 1970-01-01.
    #[must_use]
    pub fn days_from_ymd(year: i32, month: u32, day: u32) -> i32 {
        let month = i32::try_from(month).unwrap_or(1);
        let day = i32::try_from(day).unwrap_or(1);
        let y = if month <= 2 { year - 1 } else { year };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = if month > 2 { month - 3 } else { month + 9 };
        let doy = (153 * mp + 2) / 5 + day - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The year, month (1 to 12) and day of the month `days` after
    /// 1970-01-01.
    #[must_use]
    pub fn ymd_from_days(days: i32) -> (i32, u32, u32) {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i32::from(month <= 2);
        (
            year,
            u32::try_from(month).unwrap_or(1),
            u32::try_from(day).unwrap_or(1),
        )
    }

    /// The day of the week `days` falls on: 0 for Monday to 6 for Sunday.
    #[must_use]
    pub fn weekday(days: i32) -> u32 {
        // 1 January 1970 was a Thursday.
        u32::try_from((days + 3).rem_euclid(7)).unwrap_or(0)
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

/// Templates with values in braces, such as `{date} {title}`, as a
/// `TemplateField` shows and edits them.
pub mod template {
    /// A piece of a template's line: words, or a value shown as its label.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Part {
        /// The words, or the value's label.
        pub text: String,
        /// Whether it's a value.
        pub token: bool,
    }

    /// `text`'s lines that aren't blank, each as its words and values.
    /// A `{key}` that `label` names is a value; any other stays in the
    /// words as typed. Words are trimmed at each end.
    pub fn lines(text: &str, label: impl Fn(&str) -> Option<String>) -> Vec<Vec<Part>> {
        text.lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| parts(line, &label))
            .collect()
    }

    /// One line as its words and values.
    fn parts(line: &str, label: &impl Fn(&str) -> Option<String>) -> Vec<Part> {
        let mut parts = Vec::new();
        let mut words = String::new();
        let mut rest = line;
        let flush = |words: &mut String, parts: &mut Vec<Part>| {
            let trimmed = words.trim();
            if !trimmed.is_empty() {
                parts.push(Part {
                    text: trimmed.to_owned(),
                    token: false,
                });
            }
            words.clear();
        };
        while let Some(open) = rest.find('{') {
            let Some(close) = rest[open..].find('}').map(|close| open + close) else {
                break;
            };
            words.push_str(&rest[..open]);
            let key = &rest[open + 1..close];
            if let Some(text) = label(key) {
                flush(&mut words, &mut parts);
                parts.push(Part { text, token: true });
            } else {
                words.push_str(&rest[open..=close]);
            }
            rest = &rest[close + 1..];
        }
        words.push_str(rest);
        flush(&mut words, &mut parts);
        parts
    }

    /// `text` with `{key}` put in at byte offset `at` (moved back to the
    /// start of a character if it's inside one, and kept to the text's
    /// end), and the byte offset just after it. With no `at`, it goes at
    /// the end, after a space unless the text is empty or already ends
    /// in white space.
    #[must_use]
    pub fn inserted(text: &str, at: Option<usize>, key: &str) -> (String, usize) {
        let token = format!("{{{key}}}");
        let Some(at) = at else {
            let joined = if text.is_empty() || text.ends_with(char::is_whitespace) {
                format!("{text}{token}")
            } else {
                format!("{text} {token}")
            };
            let caret = joined.len();
            return (joined, caret);
        };
        let mut at = at.min(text.len());
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        let joined = format!("{}{token}{}", &text[..at], &text[at..]);
        (joined, at + token.len())
    }
}

#[cfg(test)]
mod tests {
    use super::{colour, combo, dates, fields, menus, tags, template};

    #[test]
    fn menu_access_keys() {
        let item = |title: &str, choosable| menus::Item {
            title: title.to_owned(),
            choosable,
        };
        assert_eq!(menus::access_key("“Recent” services"), "R");
        assert_eq!(menus::access_key("…"), "");
        let list = [
            item("Save", true),
            item("Save as…", true),
            item("Print", false),
            item("Properties", true),
        ];
        assert_eq!(menus::find(&list, "s", None), Some(0));
        assert_eq!(menus::find(&list, "S", Some(0)), Some(1));
        assert_eq!(menus::find(&list, "s", Some(1)), Some(0));
        // Items that can't be chosen are passed over.
        assert_eq!(menus::find(&list, "p", None), Some(3));
        assert_eq!(menus::count(&list, "p"), 1);
        assert_eq!(menus::count(&list, "s"), 2);
        // Keys that aren't letters, such as the arrows, choose nothing.
        assert_eq!(menus::find(&list, "\u{f700}", None), None);
        assert_eq!(menus::find(&[], "a", None), None);
    }

    #[test]
    fn menu_shapes() {
        let line = |level, hidden, separator| menus::Line {
            level,
            hidden,
            separator,
        };
        let lines = [
            line(0, false, true),  // 0: a divider first, dropped
            line(0, false, false), // 1: an item
            line(0, false, false), // 2: a submenu
            line(1, false, false), // 3
            line(1, true, false),  // 4: hidden
            line(0, false, true),  // 5: a divider
            line(0, false, true),  // 6: a second divider, dropped
            line(0, false, false), // 7: a submenu with every line hidden
            line(1, true, false),  // 8
            line(0, false, false), // 9: written as a submenu with no lines
            line(0, true, false),  // 10: hidden
            line(0, false, true),  // 11: a divider last, dropped
        ];
        let shown = menus::children(&lines, None);
        let at: Vec<usize> = shown.iter().map(|s| s.at).collect();
        assert_eq!(at, [1, 2, 5, 9]);
        assert!(shown[1].submenu && !shown[0].submenu && !shown[3].submenu);
        assert_eq!(menus::children(&lines, Some(2)).len(), 1);
        assert_eq!(menus::run(&lines, None, 0), [1]);
        assert_eq!(menus::head(&lines, None, 0), Some(2));
        assert_eq!(menus::run(&lines, None, 1), [5, 9]);
        assert_eq!(menus::head(&lines, None, 1), None);
        assert_eq!(menus::run(&lines, None, 2), Vec::<usize>::new());
    }

    #[test]
    fn fields_become_runs_and_back() {
        let fields = [("title".to_owned(), 3), ("ccli".to_owned(), 2)];
        let shown = fields::shown("{title} – {ccli} {other} {", &fields);
        let runs = fields::runs(&shown);
        assert_eq!(runs.len(), 2);
        assert_eq!((runs[0].key.as_str(), runs[0].cells), ("title", 3));
        assert_eq!((runs[1].key.as_str(), runs[1].cells), ("ccli", 2));
        assert_eq!(runs[0].start, 0);
        assert!(shown.ends_with(" {other} {"));
        assert_eq!(fields::template(&shown), "{title} – {ccli} {other} {");
        let labels = [("title".to_owned(), "Title".to_owned())];
        assert_eq!(fields::readable(&shown, &labels), "Title – ccli {other} {");
        // Pills side by side stay apart.
        let pair = fields::shown("{title}{title}", &fields);
        assert_eq!(fields::runs(&pair).len(), 2);
        assert_eq!(fields::template(&pair), "{title}{title}");
        // What is left of a run cut apart is dropped.
        let run = &shown[runs[0].start..runs[0].end];
        let tail = &run[run.len() - 4..];
        assert_eq!(fields::template(&format!("a{tail}b")), "ab");
        // Keys that can't be spelt stay as they are.
        assert_eq!(fields::shown("{é}", &[("é".to_owned(), 2)]), "{é}");
    }

    #[test]
    fn the_cursor_steps_over_runs() {
        let fields = [("name".to_owned(), 4)];
        let shown = fields::shown("Hi {name}!", &fields);
        let run = fields::runs(&shown).remove(0);
        assert_eq!(run.start, 3);
        assert_eq!(fields::snap(&shown, run.start + 2), run.start);
        assert_eq!(fields::snap(&shown, run.end - 2), run.end);
        assert_eq!(fields::snap(&shown, 1), 1);
        assert_eq!(
            fields::beside(&shown, run.end, false),
            Some((run.start, run.end))
        );
        assert_eq!(
            fields::beside(&shown, run.start, true),
            Some((run.start, run.end))
        );
        assert_eq!(fields::beside(&shown, 1, true), None);
        assert_eq!(fields::copied(&shown, 0, run.end + 1), "Hi {name}!");
        assert_eq!(fields::copied(&shown, run.end - 1, 1), "i {name}");
    }

    #[test]
    fn a_pill_moves_in_one_change() {
        let fields = [("a".to_owned(), 2)];
        let shown = fields::shown("x {a} yz", &fields);
        let run = fields::runs(&shown).remove(0);
        let apply = |edit: fields::Edit| {
            format!(
                "{}{}{}",
                &shown[..edit.start],
                edit.text,
                &shown[edit.end..]
            )
        };
        let to_end = fields::moved(&shown, run.start, shown.len()).unwrap();
        assert_eq!(fields::template(&apply(to_end)), "x  yz{a}");
        let to_start = fields::moved(&shown, run.start, 0).unwrap();
        assert_eq!(fields::template(&apply(to_start)), "{a}x  yz");
        assert_eq!(fields::moved(&shown, run.start, run.end), None);
        assert_eq!(fields::moved(&shown, 1, 0), None);
    }

    #[test]
    fn halves_and_steps_land_on_characters() {
        let text = "aé€b";
        assert_eq!(fields::middle(text, 0, text.len()), 3);
        assert_eq!(fields::middle(text, 3, 4), 3);
        assert_eq!(fields::next(text, 1), 3);
        assert_eq!(fields::next(text, text.len()), text.len());
        assert_eq!(fields::previous(text, 3), 1);
        assert_eq!(fields::previous(text, 0), 0);
    }

    #[test]
    fn a_difference_is_one_change() {
        let edit = fields::difference("Dear {name}", "Dear X").unwrap();
        assert_eq!((edit.start, edit.end, edit.text.as_str()), (5, 11, "X"));
        assert_eq!(fields::difference("same", "same"), None);
        let edit = fields::difference("aé", "aéb").unwrap();
        assert_eq!((edit.start, edit.end, edit.text.as_str()), (3, 3, "b"));
        let edit = fields::difference("aaa", "aa").unwrap();
        assert_eq!(edit.end - edit.start, 1);
    }

    #[test]
    fn fields_go_at_the_end_after_a_space() {
        assert_eq!(fields::appended("", "{name}"), "{name}");
        assert_eq!(fields::appended("Dear", "{name}"), " {name}");
        assert_eq!(fields::appended("Dear ", "{name}"), "{name}");
        assert_eq!(fields::appended("Señor\n", "{name}"), "{name}");
        assert_eq!(fields::appended("Liebe Grüße", "{name}"), " {name}");
    }

    #[test]
    fn typing_finds_an_item_as_words_font_box_does() {
        let list = ["Arial", "Avenir", "Georgia", "Noto Sans", "Open Sans"];
        assert_eq!(combo::matching(&list, "geo"), Some(2));
        assert_eq!(combo::matching(&list, "A"), Some(0));
        assert_eq!(combo::matching(&list, "av"), Some(1));
        // Only the start of a name counts.
        assert_eq!(combo::matching(&list, "sans"), None);
        assert_eq!(combo::matching(&list, ""), None);
        // Not an item: where it would be.
        assert_eq!(combo::nearest(&list, "Helvetica"), Some(3));
        assert_eq!(combo::nearest(&list, "zzz"), Some(4));
        assert_eq!(combo::nearest::<&str>(&[], "a"), None);
        assert_eq!(combo::byte_offset("Español", 6), 7);
        assert_eq!(combo::byte_offset("Español", 99), 8);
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

    #[test]
    fn templates_read_as_words_and_values() {
        let label = |key: &str| match key {
            "date" => Some("Date".to_owned()),
            "title" => Some("Title".to_owned()),
            _ => None,
        };
        let part = |text: &str, token| template::Part {
            text: text.to_owned(),
            token,
        };
        assert_eq!(
            template::lines("{date} – {title}", label),
            [vec![
                part("Date", true),
                part("–", false),
                part("Title", true)
            ]]
        );
        // Blank lines are left out; a key it doesn't know stays as typed.
        assert_eq!(
            template::lines("Hello {name}\n\n  {title}  \n{open", label),
            [
                vec![part("Hello {name}", false)],
                vec![part("Title", true)],
                vec![part("{open", false)],
            ]
        );
        assert_eq!(
            template::lines("", label),
            Vec::<Vec<template::Part>>::new()
        );
    }

    #[test]
    fn values_go_in_at_the_cursor() {
        assert_eq!(
            template::inserted("", None, "date"),
            ("{date}".to_owned(), 6)
        );
        assert_eq!(
            template::inserted("{title} –", None, "date"),
            ("{title} – {date}".to_owned(), 18)
        );
        assert_eq!(
            template::inserted("{title}\n", None, "date"),
            ("{title}\n{date}".to_owned(), 14)
        );
        assert_eq!(
            template::inserted("Part of ", Some(5), "series"),
            ("Part {series}of ".to_owned(), 13)
        );
        // Past the end, or inside a character.
        assert_eq!(
            template::inserted("ab", Some(9), "x"),
            ("ab{x}".to_owned(), 5)
        );
        assert_eq!(
            template::inserted("é", Some(1), "x"),
            ("{x}é".to_owned(), 3)
        );
    }
    #[test]
    fn dates_go_both_ways() {
        assert_eq!(dates::days_from_ymd(1970, 1, 1), 0);
        assert_eq!(dates::days_from_ymd(2026, 12, 6), 20_793);
        assert_eq!(dates::days_from_ymd(1969, 12, 31), -1);
        assert_eq!(dates::ymd_from_days(20_793), (2026, 12, 6));
        assert_eq!(dates::ymd_from_days(-1), (1969, 12, 31));
        assert_eq!(
            dates::ymd_from_days(dates::days_from_ymd(2028, 2, 29)),
            (2028, 2, 29)
        );
        assert_eq!(dates::weekday(0), 3);
        assert_eq!(dates::weekday(20_793), 6);
    }
}
