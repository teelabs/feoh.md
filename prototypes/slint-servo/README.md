# Slint + Servo FeOH prototype

This isolated prototype checks whether FeOH can retain its Comrak-generated,
sanitized GitHub-style HTML while replacing the GTK/WebKitGTK shell and renderer
with Slint and Servo. It does not change the released application.

## Build and run

From the repository root:

```sh
prototypes/slint-servo/scripts/cargo-limited.sh run --release --manifest-path prototypes/slint-servo/Cargo.toml -- prototypes/slint-servo/examples/preview-sample.md
```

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

Links using `file:` remain in the preview; other navigations are handed to the
system browser.

The integration is based on Slint's upstream Servo example and currently uses
the same pinned Slint revision and Servo 0.7 series as that integration. Servo's
embedding API and this Slint rendering bridge are experimental. Treat this as a
feasibility spike, not a supported application build. The pinned Slint revision
requires Rust 1.95 or newer; the released application currently has a lower MSRV.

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
