# opal-fluent: rules for contributors and agents

- **Fluent, not Opal.** Controls must not use an app's words, commands, settings, icons or colours, and must not import from any app crate. App-only tokens stay in the app.
- **No words of its own.** Labels are properties. The few shared words go through globals that each app fills from its own translations with `opal_fluent::install!`. Gallery samples are neutral and written in place.
- **Stand alone.** A control another app is likely to use works without anything at window level (it draws its own popups).
- **Tokens only.** Use `FluentTheme`, `TypeScale` and `Motion` from `ui/theme.slint`. No literal colours, no text smaller than 13px, and reduced motion is respected.
- **Files.** Use one `.slint` file per family of controls, or add to `widgets.slint`. Components are `export component PascalCase` and file names are kebab-case.
- **Check before a PR.** Look at the control in the gallery in light, dark, `--long` and a narrow window, and run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. Regenerate the opal-design boards (`tools/build_fluent.py`) and update `fluent/sizes.json` if a board grew.
- **Releases.** Tag `vX.Y.Z`. Apps depend on a tag and must use the same pinned Slint release.
- **Design.** Proposed controls are drawn first as boards in opal-design (`fluent/`). The spec is opal-presenter's `docs/design/interface.md`, and copy follows opal-design's `writing.md`.
