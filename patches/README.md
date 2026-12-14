# GPUI, patched

Copies of gpui-pre 0.3.16 (zed@344bcda) crates from crates.io, the
snapshot gpui-kit 0.13 pins, with these changes. Each is marked in the
code; `grep -rn "Mini patch\|Alto patch"` finds them. Bump them together,
with gpui-kit, and drop a change once upstream has it.

- **Custom cursors** (Mini patch): `CursorStyle::Custom`, made from pixels
  by `CustomCursor::register`. macOS makes an NSCursor, Windows an HCURSOR,
  X11 a RENDER cursor, Wayland a shared-memory buffer on the cursor
  surface; each falls back to a system cursor. `gpui-pre`, `-macos`,
  `-windows`, `-linux`.
- **Dragging files out** to other apps on Windows (zed#66635) and X11, and
  Windows drag positions at the window's DPI (Mini patch). `-windows`,
  `-linux`.
- **Fallback fonts on Windows** (Alto patch): looked up in the fonts an app
  adds too, not only the system's, so bundled icon fonts draw; and the
  text system can be made without a GPU, for tests. `-windows`.
- **Variable fonts** (Alto patch): a font added from bytes gives each named
  instance (Regular, Bold…), so bold draws bold. `-apple` (Core Text) and
  `-wgpu` (cosmic-text, used on Linux).
- **Asking for attention on Wayland** (Alto patch): xdg-activation, which
  upstream leaves empty. `-linux`.
- **Steady while a window is resized on macOS** (Mini patch): the content
  shook as the edge was dragged. The view pins a frame to the top left
  rather than stretching it to the new size (`layerContentsPlacement`), and
  a frame drawn during the resize first lets the frames already sent
  finish, so none at an older size lands after it. Both as Avalonia does.
  `-macos`, `-apple`.

- **A picture under the pointer when a file drag leaves the window** (Mini
  patch): `FileDragPaths::with_image(DragImage)`, shown by macOS (the first
  dragging item's contents), Windows (the shell's drag image helper) and
  Wayland (the drag's icon surface) in place of the files' icons. Offered
  upstream from sanford/gpui's `external-drag-image`. `gpui-pre`,
  `-macos`, `-windows`, `-linux`.

gpui-pre's examples are left out of `gpui-pre`.

## Moving to a new snapshot

Both apps move together: SuperCapture's gpui-kit pins the snapshot, so
start from the one a new gpui-kit pins.

1. **Save the patches** as one diff per crate, against the version they
   were made on:

   ```sh
   R=$(ls -d ~/.cargo/registry/src/index.crates.io-*/ | head -1)
   for c in gpui-pre gpui-pre-macos gpui-pre-apple gpui-pre-windows gpui-pre-linux gpui-pre-wgpu; do
     (cd "$R$c-0.3.16" && diff -ru src "$OLDPWD/patches/$c/src") > "$c.diff"
   done
   ```
2. **Fetch the new versions** (`cargo update -p gpui-pre` in an app, then
   `cargo fetch`) and copy each crate into `patches/`, replacing the old.
3. **Apply each diff** (`patch -p0`), fixing what no longer fits.
4. **Drop gpui-pre's `examples/`** and its `[[example]]` tables from its
   `Cargo.toml` (5 MB that's never built).
5. **Build and test both apps on all three platforms.** On remote hosts,
   delete the old copies before copying, so no old file lingers.

