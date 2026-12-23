# ADR 0001: GTK and WebKit rendering stack

- Status: Historical; applies to the earlier GTK viewer
- Date: 2026-12-18

## Context

The MVP is a Linux desktop Markdown viewer that should start quickly, keep its native implementation small, and display familiar GitHub themes. It needs GFM, sanitized raw HTML, diagrams, relative images, and HTML export.

## Decision

Use Rust with GTK4 for the native window and controls, WebKitGTK 6 for the rendered HTML, Comrak for GFM parsing and syntax highlighting, and Ammonia to sanitize generated HTML. Bundle GitHub Light and Dark CSS. Bundle Mermaid Tiny 12.3.0 only when needed and keep it as a sibling file in exported assets.

## Consequences

- HTML and CSS provide broad theme compatibility without a custom native renderer.
- GTK and WebKitGTK development packages are Linux build requirements.
- WebKitGTK contributes a subprocess and memory cost that must be included in measurements.
- Mermaid Tiny supports fewer diagram types than full Mermaid; the bundle remains smaller.
- Export copies local image references into a sibling assets directory and does not download remote images.
