# Slint + Servo FeOH prototype

This isolated prototype checks whether FeOH can retain its Comrak-generated,
sanitized GitHub-style HTML while replacing the GTK/WebKitGTK shell and renderer
with Slint and Servo. It does not change the released application.

## Build and run

From the repository root:

```sh
cargo run --release --manifest-path prototypes/slint-servo/Cargo.toml -- prototypes/slint-servo/examples/preview-sample.md
```

The prototype writes the rendered page to a temporary HTML file and keeps that
file alive while Servo is running. The renderer's `<base>` URL continues to
point at the Markdown file's directory, so relative local image links resolve.
Light and dark HTML are both rendered; the Slint color scheme selects which
page Servo displays. Use Open or Ctrl+O to load another Markdown file, choose
System, Light, or Dark from the theme selector, and open Export or press Ctrl+X
to save the current document as HTML.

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
