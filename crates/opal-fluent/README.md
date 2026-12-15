# opal-fluent

Fluent (WinUI 3) controls for [Slint](https://slint.dev), shared by Opal
and other apps: theme tokens, icons, info bars, dialogs and flyouts,
number, slider, tags, radio buttons, a progress bar and ring, an
expander, a person picture, an editable combo box, a text box with field pills, font, weight and colour fields, a combo box and a compact drop-down, a combo field that completes as you type, a date field and calendar, a search field, a template field, segmented buttons, a selector bar, chips, notice bars, a progress card, a tile grid, a data table, the ribbon, a
gallery picker with its own flyout, menus written once as lists and drawn as Windows 11's or by Slint, and more. None of them holds words, icons or colours of an app's own.

## Using it

Add the crate as a dependency and a build dependency, beside `slint` and
`slint-build` at the same release Opal pins. In `build.rs`:

```rust
let config = slint_build::CompilerConfiguration::new()
    .with_library_paths(opal_fluent::library_paths());
slint_build::compile_with_config("ui/app.slint", config).unwrap();
```

Import controls in Slint:

```slint
import { FluentTheme, TypeScale } from "@opal-fluent/theme.slint";
import { InfoBar, InfoSeverity, NumberField } from "@opal-fluent/widgets.slint";
```

Re-export the shared globals from your main `.slint` file, so Slint
generates them, and fill them in each window with your own words:

```slint
export { HelpTips, InfoBarText, TagTools } from "@opal-fluent/widgets.slint";
export { ComboTools } from "@opal-fluent/combo-box.slint";
export { FieldTextTools, InsertField } from "@opal-fluent/field-text-box.slint";
export { ColourTools, ParsedColour } from "@opal-fluent/colour-picker.slint";
export { GalleryItem, GalleryTools } from "@opal-fluent/ribbon.slint";
export { MenuChoice, Menus } from "@opal-fluent/menus.slint";
```

```rust
use generated::{ColourTools, ComboTools, FieldTextTools, GalleryItem, GalleryTools, HelpTips, InfoBarText, MenuChoice, Menus, ParsedColour, TagTools};
opal_fluent::install!(window, texts);
```

Dates have their own global, `DateTools`, since how a date is written
depends on the app's language: re-export it (`export { DateTools } from
"@opal-fluent/calendar.slint";`) and set its `format`, `spoken` and
`month-title` callbacks and its words in each window that has a
`DateField` or `Calendar`. Dates are days since 1 January 1970.

`ComboBox` (from `@opal-fluent/fields.slint`) takes the place of
std-widgets' `ComboBox`, with the same `model`, `current-index`,
`current-value`, `enabled` and `selected(value)`, drawn as Fluent draws it:
an accent line along its foot while it has the keyboard, rather than a
focus border. Set `accessible-label` to say what it chooses.

```slint
ComboBox {
    width: 200px;
    model: ["Use system setting", "Light", "Dark"];
    current-index <=> appearance;
    accessible-label: "Appearance";
    selected(value) => { /* the choice changed */ }
}
```

Unlike std-widgets' combo box:

- `current-value` is read only; set `current-index` to choose.
- `current-index` -1 (or any index outside `model`) means nothing is
  chosen and shows `placeholder-text`. A new `model` leaves
  `current-index` as it is.
- `selected` runs only when the choice changes, after `current-index`
  has changed.
- While it is closed, Up and Down change the choice, a letter chooses the
  next choice starting with it, and the scroll wheel does nothing. Return,
  Space, F4 or Alt+Down open the list; in it, Home, End, Page Up, Page Down
  and letters move too, and Escape or Tab close it without choosing.
- The list shows up to 10 rows and scrolls past that.
- `open()` opens the list, as a click does.

`DropDown` is its compact form for a ribbon row (22 px tall), with the same
list.

`ComboField` leaves matching to the app: give it a `complete` callback
that returns a `Completed` (from `@opal-fluent/fields.slint`).

`TemplateField` edits a template with values in braces (`{date} {title}`)
and shows the values as chips while it doesn't have the cursor. Give it
the values' labels as `tokens` (`TemplateToken`s), and call `insert(key)`
from a button or menu beside it to put a value in at the cursor. Its
global, `TemplateTools`, has its own installer: re-export `TemplateTools`,
`TemplateLine`, `TemplateEdit` and `TokenPart` from `@opal-fluent/fields.slint`,
and call `opal_fluent::install_templates!(window)` in each window that has
one.

## Text with field pills

`FieldTextBox` is a text box (several lines, or one with `single-line`)
with a pill under it for each field the text can hold. A pill puts its
field's code in at the cursor, in place of any selection, as if typed (so
Undo takes it out), or where it's dragged to. The pills' words and codes
come in as `fields`.

```slint
import { FieldTextBox } from "@opal-fluent/field-text-box.slint";
FieldTextBox {
    text <=> letter;
    label: "Letter";
    fields-label: "Fields";
    fields: [{ label: "Name", code: "{name}" }, { label: "Date", code: "{date}" }];
}
```

A drag from a pill carries an `opal_fluent::fields::FieldDrag`, for an
app that draws its own drag ghost.

Give it `tokens` too (each field's key without its braces, and its label)
and each field in the text is a pill while you write: the cursor steps over
it, Backspace and Delete take it out whole, and it can be dragged to
another place. Copying gives `{key}` codes, and pasting codes turns them
back into pills. The window needs `opal_fluent::install!`, with
`FieldRun`, `FieldEdit` and `TemplateToken` in scope.

`DateField` can start with no date (`empty`, with a `placeholder`) and, with
`clearable`, have its date taken away again. `opal_fluent::dates` turns
dates into the days since 1970 the field holds, and back.

## Menus

Write a menu as a list of `MenuChoice` lines and give it to a `ChoiceMenu`
(a right-click or button menu; call `open` to open it) or, for a menu bar,
`ChoiceMenuBar`. Set `Menus.own` to draw them as Windows 11 draws WinUI's
menus; leave it off and `ChoiceMenu` draws the same list with Slint's own
menus (the system's on macOS). For a menu bar Slint draws, give the list to
a `MenuBar` the way `ChoiceMenu`'s own `Menu` does.

```slint
import { ChoiceMenu, MenuChoice, Menus } from "@opal-fluent/menus.slint";
menu := ChoiceMenu {
    choices: [
        { id: "cut", text: "Cut", disabled: !has-selection },
        { separator: true },
        { id: "more", text: "More" },
        { id: "more.a", text: "A", level: 1 },
    ];
    chosen(id) => { /* run it */ }
}
// In the window's top FocusScope, for Alt, F10 and access keys:
capture-key-pressed(event) => { Menus.pressed(event) ? accept : reject }
capture-key-released(event) => { Menus.released(event) ? accept : reject }
// And when the window's size changes:
Menus.window-width = self.width; Menus.window-height = self.height;
```

Declare a `ChoiceMenuBar` after what it sits over, so the key tips under its
titles show, and give the keyboard back in its `keyboard-returned`
(Escape or Alt after the bar took it).

Tell `opal_fluent::menus::right_button` when the right button goes down
and up (before the window handles it), so a `ChoiceMenu` drawn by the app
opens on a right-click over what it holds.

## Seeing the controls

```sh
cargo run -p opal-fluent-gallery            # add --dark, --long, --size 480x900 or --scroll 3300
```

The files are under MPL-2.0; the icons are Microsoft's Fluent UI System
Icons, under MIT (see `icons/NOTICE`).
