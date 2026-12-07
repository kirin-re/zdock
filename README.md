# zdock

Docking layouts for [zgui](https://github.com/zortax/zgui) with tab groups and nested splits. This is the foundation for [kirin's workspace system](https://github.com/kirin-re/kirin).

## Usage

`zdock` depends on the git version of `zgui`, which patches `fontique`. Because Cargo only applies patches from the root workspace, add this to your app's `Cargo.toml`:

```toml
[patch.crates-io]
fontique = { git = "[https://github.com/kirin-re/zgui](https://github.com/kirin-re/zgui)" }

```

## Example

```sh
cargo run --example dock
```

## Theming

The stylesheet uses `zgui-ui` tokens. You can override these CSS variables:

| Variable | Styles |
| --- | --- |
| `--zdock-panel` | Dock and panel frame background |
| `--zdock-tab-bar` | Tab bar background |
| `--zdock-tab-active` | Selected and dragged tab background |
| `--zdock-hover` | Hover state for tabs and close buttons |
| `--zdock-chrome-border` | Borders for tabs, tab bars, splitters, and dragged tab outlines |
| `--zdock-drop-target` | Drop target preview while dragging a tab |
