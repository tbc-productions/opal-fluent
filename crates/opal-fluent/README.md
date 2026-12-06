# opal-fluent

Fluent (WinUI 3) controls for [Slint](https://slint.dev), shared by Opal
and other apps: theme tokens, icons, info bars, dialogs and flyouts,
number, slider, tags, radio buttons, a progress bar, font, weight and colour fields, a data table, the ribbon, a
gallery picker with its own flyout, and more. None of them holds words, icons or colours of an app's own.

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
export { FontTools } from "@opal-fluent/font-picker.slint";
export { ColourTools, ParsedColour } from "@opal-fluent/colour-picker.slint";
export { GalleryItem, GalleryTools } from "@opal-fluent/ribbon.slint";
```

```rust
use generated::{ColourTools, FontTools, GalleryItem, GalleryTools, HelpTips, InfoBarText, ParsedColour, TagTools};
opal_fluent::install!(window, texts);
```

## Seeing the controls

```sh
cargo run -p opal-fluent-gallery            # add --dark, --long or --size 480x900
```

The files are under MPL-2.0; the icons are Microsoft's Fluent UI System
Icons, under MIT (see `icons/NOTICE`).
