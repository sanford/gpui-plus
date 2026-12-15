# gpui-plus

What [GPUI](https://www.gpui.rs) apps keep writing for themselves, written
once, for SuperCapture and Alto:

- **`crates/gpui-plus`**: components, on GPUI alone. `scroll::panel` is a
  column that scrolls with a scrollbar (GPUI scrolls but draws none), or a
  row that scrolls sideways (`.horizontal()`), and
  `scroll::ScrollPanel` puts the same bar on a `uniform_list`. MPL-2.0.
- **`patches/`**: GPUI's crates, as gpui-pre 0.3.16 (zed@344bcda) publishes
  them, with the fixes our apps need. Each change is marked in the code
  (`Mini patch`, `Alto patch`, after the app it came from); see
  [patches/README.md](patches/README.md). Apache-2.0, as GPUI is.

An app uses both:

```toml
[dependencies]
gpui-plus = { git = "https://github.com/sanford/gpui-plus" }

[patch.crates-io]
gpui-pre = { git = "https://github.com/sanford/gpui-plus" }
gpui-pre-macos = { git = "https://github.com/sanford/gpui-plus" }
gpui-pre-apple = { git = "https://github.com/sanford/gpui-plus" }
gpui-pre-windows = { git = "https://github.com/sanford/gpui-plus" }
gpui-pre-linux = { git = "https://github.com/sanford/gpui-plus" }
gpui-pre-wgpu = { git = "https://github.com/sanford/gpui-plus" }
```

and keeps anything from scrolling without a bar, in its `clippy.toml`:

```toml
disallowed-methods = [
    { path = "gpui::StatefulInteractiveElement::overflow_y_scroll", reason = "no scrollbar: use gpui_plus::scroll::panel" },
    { path = "gpui::StatefulInteractiveElement::overflow_x_scroll", reason = "no scrollbar: use gpui_plus::scroll::panel" },
    { path = "gpui::StatefulInteractiveElement::overflow_scroll", reason = "no scrollbar: use gpui_plus::scroll::panel" },
]
```

What goes here: something a second app needs. One app's code stays in
that app until another wants it.

## License

The `gpui-plus` crate is MPL-2.0 (`crates/gpui-plus/LICENSE`). The
crates in `patches/` are Zed's, Apache-2.0 (`LICENSE-APACHE` in each);
`patches/README.md` lists what was changed in them.
