# gpui-plus

What [GPUI](https://www.gpui.rs) apps keep writing for themselves, written
once, for SuperCapture and Alto:

- **`crates/gpui-plus`**: components, on GPUI alone. `scroll::panel` is a
  column that scrolls with a scrollbar (GPUI scrolls but draws none), and
  `scroll::ScrollPanel` puts the same bar on a `uniform_list`. MPL-2.0.
- **`patches/`**: GPUI's crates, as gpui-pre 0.3.16 (zed@344bcda) publishes
  them, with the fixes our apps need. Each change is marked in the code
  (`Mini patch`, `Alto patch`, after the app it came from); see
  [patches/README.md](patches/README.md). Apache-2.0, as GPUI is.

An app uses both:

```toml
[dependencies]
gpui-plus = { path = "../gpui-plus/crates/gpui-plus" }

[patch.crates-io]
gpui-pre = { path = "../gpui-plus/patches/gpui-pre" }
gpui-pre-macos = { path = "../gpui-plus/patches/gpui-pre-macos" }
gpui-pre-apple = { path = "../gpui-plus/patches/gpui-pre-apple" }
gpui-pre-windows = { path = "../gpui-plus/patches/gpui-pre-windows" }
gpui-pre-linux = { path = "../gpui-plus/patches/gpui-pre-linux" }
gpui-pre-wgpu = { path = "../gpui-plus/patches/gpui-pre-wgpu" }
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
