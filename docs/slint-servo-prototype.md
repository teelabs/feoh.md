# Slint + Servo feasibility prototype

## Goal

Evaluate a custom Slint desktop shell with Servo rendering FeOH's existing
Comrak-generated, sanitized GitHub-style HTML. The prototype is isolated under
`prototypes/slint-servo/`; the GTK4/WebKitGTK release remains the production
application until the evaluation supports a deliberate migration decision.

## Current scope

- Pass Markdown through the existing `feoh-md` renderer with default light theme.
- Render light and dark pages and reload the matching page when the Slint color
  scheme changes.
- Load the rendered HTML into Servo while preserving its source-directory base
  URL for relative image resources.
- Use Slint for the shell and Servo's upstream Slint/WGPU rendering bridge.
- Route non-file top-level navigation to the system browser.
- Keep the prototype independent from the root GUI feature, GTK4 and WebKitGTK.

## Build and runtime evidence

No platform result is inferred from the upstream example's target-specific
source. Record only actual build and runtime measurements here.

The resolved Cargo graph does not contain the `gtk4` or `webkit6` crates. The
Linux release binary also has no GTK or WebKitGTK dynamic dependency. It does
use the host's font/rendering support libraries, including fontconfig,
FreeType, libstdc++, zlib, and their image/font transitive dependencies.

| Target | Build | GUI launch and Markdown render | Artifact size | Idle RSS/PSS | System GUI dependencies |
| --- | --- | --- | --- | --- | --- |
| Ubuntu 26.10 x86_64 | `cargo check` and optimized release build passed | Passed; captured the app window rendering heading, GFM table, Rust highlighting, relative SVG, Mermaid, and link | 119,655,608 bytes (119.7 MB) | RSS 305,092 kB / PSS 293,393 kB after 40 seconds | No GTK/WebKitGTK; fontconfig, FreeType, libstdc++, zlib, PNG, Brotli, and a working Vulkan/WGPU driver |
| Debian x86_64 | Pending | Pending | Pending | Pending | Pending |
| Linux ARM64 | Pending | Pending | Pending | Pending | Pending |
| macOS ARM64 | Pending | Pending | Pending | Pending | Pending |
| macOS x86_64 | Pending | Pending | Pending | Pending | Pending |
| Windows x86_64 | Pending | Pending | Pending | Pending | Pending |
| Windows ARM64 | Unverified upstream of this spike | Pending | Pending | Pending | Pending |

The Ubuntu run used a single application process; the recorded memory is a
short idle sample after the page rendered, not a long-term or cross-platform
benchmark. The current GTK/WebKit FeOH release binary on the same host is about
8.1 MB, so the Servo prototype's executable is roughly 15 times larger.

The copied bridge already selects native GPU interop by target: Vulkan/ash on
Linux, Metal/IOSurface bindings on macOS, and Direct3D 11/12 interop on Windows.
These configurations reduce the UI toolkit differences, but each target still
needs its own native toolchain and runtime validation.

## Gaps before a migration decision

- The Slint Servo integration is experimental and pinned to an older Slint git
  revision because the upstream example documents an ICU dependency conflict.
- Theme follows the platform palette; an in-app light/dark override is not
  wired in this prototype.
- The prototype has not been built across the platform matrix above.
- HTML export, live reload, file picker, accessibility, keyboard behavior,
  packaging, and Mermaid behavior need separate evaluation.
- The temporary HTML file approach validates renderer integration; the
  production design should avoid stale temporary pages and define cleanup and
  lifecycle behavior explicitly.

## Decision gate

Ubuntu x86_64 now meets the initial launch, rendering, runtime dependency, and
measurement checks. Do not commit to migration until the pinned integration's
maintenance and cross-platform status are reviewed and the remaining target
platforms are exercised. The current executable-size and memory results are
important costs for any migration decision.
