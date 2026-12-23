# Slint + Servo FeOH prototype

This viewer uses FeOH's Comrak-generated, sanitized Markdown rendering with a
Slint shell and Servo preview. The historic GTK/WebKitGTK viewer remains in the
repository.

Linux x86_64 Slint/Servo release archives are published on the project's GitHub
Releases page. They are built on Ubuntu 26.04 and require compatible system
libraries, fontconfig, FreeType, and a working Vulkan/WGPU graphics stack.
Other distributions and architectures have not yet been verified.

## Build and run

From the repository root:

```sh
prototypes/slint-servo/scripts/cargo-limited.sh run --release --manifest-path prototypes/slint-servo/Cargo.toml -- prototypes/slint-servo/examples/preview-sample.md
```

For faster local UI iterations, use:

```sh
prototypes/slint-servo/scripts/build-iteration.sh
prototypes/slint-servo/target/release/feoh-slint-servo prototypes/slint-servo/examples/preview-sample.md
```

The iteration helper reuses release dependencies when Cargo's cache permits,
while compiling the FeOH application crates without optimization or LTO. It
uses the same resource guard. The executable in `target/release` is an
iteration build after this command; run the normal guarded release build again
before using it as an optimized release. The first iteration build can take
longer when dependencies need rebuilding.

Use the same helper for local test and Clippy commands. It checks for at least
5 GiB available RAM and two logical CPUs before starting Cargo, then pins the
compiler to one CPU and one Cargo job at reduced CPU and I/O priority. It warns
and exits without starting Cargo when the minimum is not met. Formatting checks
do not compile and can run directly through Cargo.

```sh
prototypes/slint-servo/scripts/cargo-limited.sh test --manifest-path prototypes/slint-servo/Cargo.toml
prototypes/slint-servo/scripts/cargo-limited.sh clippy --manifest-path prototypes/slint-servo/Cargo.toml --all-targets -- -D warnings
prototypes/slint-servo/scripts/cargo-limited.sh build --release --manifest-path prototypes/slint-servo/Cargo.toml --bin feoh-slint-servo
```

To check toolbar icon centers, zoom padding, and theme-menu interaction on an
X11 desktop, install Python Xlib and Pillow, build the iteration executable,
and run:

```sh
python3 prototypes/slint-servo/tests/toolbar_smoke.py --capture-dir /tmp/feoh-toolbar-smoke
```

The check opens the sample with temporary settings, moves the pointer while it
exercises the menu, restores the pointer, and closes its window. It requires a
window at least 1100 pixels wide. Visual review is still needed for the icon
shapes and the overall design.

On an X11 desktop with the same Python dependencies, the reader interaction
smoke check exercises pointer cursors, both scrollbars, and TOC following:

```sh
python3 prototypes/slint-servo/tests/reader_interactions_smoke.py
```

It uses a temporary document and settings and expects a window at least
1300×680 pixels wide and high.

To verify that command-line files are saved and ordered in the recent list,
run `python3 prototypes/slint-servo/tests/file_workflow_smoke.py` against the
iteration executable. The check uses isolated temporary settings.

The prototype writes the selected rendered page to a temporary HTML file and
keeps it alive while Servo is running. The renderer's `<base>` URL continues to
point at the Markdown file's directory, so relative local image links resolve.
Use the Open menu or Ctrl+O to load another Markdown file; the menu retains the
five most recently opened files between launches. The theme selector includes
System, GitHub Light/Dark, GitLab Light/Dark, VS Code Markdown Preview
Light/Dark, and Obsidian's built-in Light/Dark appearance. Export or Ctrl+X
opens the HTML export menu.
Choosing HTML opens a save dialog and the footer briefly reports export progress
and completion.

The header has zoom out, reset to 100%, and zoom in controls. Settings lets you
show or hide the H1–H6 table of contents, move it to either side, and choose
Icons + text, Icons only, or Text only for controls. These preferences persist
between launches. Settings groups navigation and button display options in a
popover. The TOC is a compact indented list that highlights the current section.
Opening a file and starting the app both reset zoom to 100%. System appearance
follows the OS from first launch. Code blocks remain visible across themes, and
code and Mermaid copy controls use matching outline icons in the preview and
exported HTML.

The Servo preview renders supported Mermaid fences locally as images, keeping
their source available through Copy. Diagrams that the native renderer cannot
parse or that exceed its size limits fall back to displaying their source.
Raw HTML Mermaid blocks are not covered by the native preview renderer.
The preview accepts up to 64 KiB, 500 lines or statements, and 500 graph edges
per diagram; images are limited to 4096 pixels in either dimension. Mermaid
rendering in exported HTML continues to use the bundled Mermaid runtime.

Links using `file:` remain in the preview; other navigations are handed to the
system browser.

The integration is based on Slint's upstream Servo example and currently uses
the same pinned Slint revision and Servo 0.7 series as that integration. Servo's
embedding API and this Slint rendering bridge are experimental. The pinned Slint
revision requires Rust 1.95 or newer when building from source.

## Platform measurement record

See [the feasibility notes](../../docs/slint-servo-prototype.md) for the
platform build matrix, runtime dependency inspection, binary size, memory use,
and known gaps. Measurements must be filled from actual builds; a target listed
in the upstream example is not evidence that FeOH has been built or validated
there.

## Third-party code

The Slint-to-Servo bridge source and UI are adapted from Slint's `examples/servo`
under MIT. Servo is MPL-2.0. FeOH's own source remains MIT. See
`THIRD_PARTY_NOTICES.md` and the license headers in the adapted files.
