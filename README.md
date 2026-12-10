# opal-fluent

Fluent (WinUI 3) controls for [Slint](https://slint.dev), shared by the Opal apps (Opal Presenter, Opal Producer). Includes the theme tokens, icons, fields, dialogs, tables, menus, the ribbon and pickers.

- `crates/opal-fluent`: the library. Usage is in [its README](crates/opal-fluent/README.md).
- `apps/opal-fluent-gallery`: every control on one page, for checking by eye. It's a developer tool and is never shipped.

## Using it in an app

Add the same pinned Slint release this repo uses, plus this crate as a dependency and a build dependency:

```toml
opal-fluent = { git = "https://git.tbcproductions.net/tbcproductions/opal-fluent.git", tag = "v0.1.0" }
```

Then pass `opal_fluent::library_paths()` to `slint_build`, import from `@opal-fluent/…`, and call `opal_fluent::install!` once for each window.

## Checking a change

```bash
cargo run -p opal-fluent-gallery -- --dark --long
```

Check every control you changed in light and dark, with `--long`, and in a narrow window (`--size 480x900`). Then regenerate the design boards in opal-design:

```bash
python3 tools/build_fluent.py ~/Developer/opal-fluent
```

Licence: MPL-2.0. The icons are Fluent UI System Icons (MIT): see `crates/opal-fluent/icons/`.
