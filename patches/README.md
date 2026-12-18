# GPUI, patched

Copies of GPUI 0.3.0's crates from crates.io (zed-industries/gpui, tag
`v0.3.0`, the version gpui-kit 1.0 pins), with the changes below. They're
made from one branch, `gpui-plus-0.3.0` in sanford/gpui: v0.3.0 with each
change as a commit of its own. Change the branch, then make the copies
again from it (below); don't edit a copy by hand. Drop a change once a
GPUI release has it.

Merged upstream after 0.3.0, so here until the next release:

- **A file dropped after a key press is taken** (zed-industries/gpui#323,
  by alex-vas). `gpui`.
- **Variable fonts** (#313): a font added from bytes gives each named
  instance (Regular, Bold…), so bold draws bold. `gpui_platform_apple`,
  `gpui_platform_windows`, `gpui_renderer_wgpu`.
- **Fallback fonts on Windows** (#312): looked up in the fonts an app adds
  too, so bundled icon fonts draw. `gpui_platform_windows`.
- **Dragging files out on Windows** (#316). `gpui`,
  `gpui_platform_windows`.
- **Asking for attention on Wayland** (#307). `gpui_platform_linux`.
- **Steady while a window is resized on macOS** (#305).
  `gpui_platform_macos`, `gpui_platform_apple`.

Offered upstream, not merged yet:

- **Dragging files out on X11** (#306). `gpui_platform_linux`. Its tests
  here follow #316, which made `FileDragPaths::new` resolve relative
  paths: #306 needs the same once it's rebased.
- **An element can capture the mouse, and the capture lasts** (#487):
  `.capture_mouse(button)`; the capture survives redraws. `gpui`.
- **A picture under the pointer when a file drag leaves the window**
  (#510): `FileDragPaths::with_image(DragImage)`, on macOS, Windows and
  Wayland. `gpui`, `gpui_platform_macos`, `gpui_platform_windows`,
  `gpui_platform_linux`. It adds the `NSBitmapImageRep` and `NSImageRep`
  features to `objc2-app-kit` in GPUI's workspace, which the copy of
  `gpui_platform_macos` has in its own `Cargo.toml`.

Ours alone (marked `Mini patch` or `Alto patch` in the code):

- **Custom cursors**: `CursorStyle::Custom`, made from pixels by
  `CustomCursor::register`. macOS makes an NSCursor, Windows an HCURSOR at
  each window's DPI, X11 a RENDER cursor, Wayland a shared-memory buffer on
  the cursor surface; each falls back to a system cursor, as the web does.
  `gpui`, `gpui_platform_macos`, `gpui_platform_windows`,
  `gpui_platform_linux`, `gpui_platform_web`.
- **The Windows text system without a window** (marked `Alto patch`):
  `DirectWriteTextSystem::without_gpu`, exported, for Alto's test of a
  variable font (a headless platform's text system knows no fonts).
  `gpui_platform_windows`.
- **A picture dragged out of a browser drops as a file on macOS**: Chrome,
  Brave and Safari drag a picture's bytes and a promise of a file; the drop
  writes it under the temporary folder, named for its address.
  `gpui_platform_macos`.

`gpui`'s examples are left out of the copy (5 MB that's never built).

## Making the copies

The branch changes only `src/` and `test_fonts/` in each crate (and the
workspace's `objc2-app-kit` features), so a copy is the crate from
crates.io with those two folders from the branch. From a checkout of
sanford/gpui at `gpui-plus-0.3.0`, in `$GPUI`, run in this folder:

```sh
R=$(ls -d ~/.cargo/registry/src/index.crates.io-*/ | head -1)
for c in gpui gpui_platform_apple gpui_platform_linux gpui_platform_macos \
         gpui_platform_web gpui_platform_windows gpui_renderer_wgpu; do
  rm -rf "./${c:?}" && cp -R "$R$c-0.3.0" "$c"
  rm -f "$c/.cargo_vcs_info.json" "$c/.cargo-ok"
  for d in src test_fonts; do
    [ -d "$GPUI/crates/$c/$d" ] && rm -rf "./${c:?}/${d:?}" && cp -R "$GPUI/crates/$c/$d" "$c/"
  done
done
rm -rf gpui/examples
```

(`cargo fetch` in an app on gpui 0.3.0 puts the crates in the registry.)
Then take the `[[example]]` tables out of `gpui/Cargo.toml`, and add the
two features above to `gpui_platform_macos/Cargo.toml`.

## Moving to a new GPUI release

Both apps move together: SuperCapture's gpui-kit pins the release, so
start from the one a new gpui-kit pins.

1. **Rebase the branch** onto the new tag, as `gpui-plus-NEW`:
   `git rebase --onto vNEW v0.3.0` from a copy of `gpui-plus-0.3.0`.
   Drop the commits the release has; fix what no longer fits, each in a
   commit of its own.
2. **Check it in the GPUI checkout**: clippy with `-D warnings` and
   nextest for `gpui` and the platform crates, on macOS, Linux and
   Windows.
3. **Make the copies again** from it, as above, for the new version.
4. **Build and test both apps on all three platforms.** On remote hosts,
   delete the old copies before copying, so no old file lingers.
