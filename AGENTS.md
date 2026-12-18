# Project guidance

- Keep the viewer small: GTK4 for the desktop shell, WebKitGTK for HTML/CSS rendering, Comrak for GFM, and Ammonia for sanitization.
- Preserve a clear boundary between Markdown rendering/export and GTK UI behavior.
- Sanitize generated HTML; keep WebKit file and universal access disabled. External links must be handed to the system browser.
- Never fetch remote images during export. Export only copies local image files referenced by the current Markdown document.
- Keep Mermaid Tiny conditional and pinned; preserve its license notice.
- Add focused renderer coverage for behavior changes. Run formatting, tests, and clippy before integration.
- Update `CHANGELOG.md` for user-visible changes and scan all version files before integration.
- Keep docs project-specific and free of machine-specific environment details.
