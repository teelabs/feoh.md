# Changelog

All notable changes to feoh.md are documented here.

## [Unreleased]

### Added

- Initial Linux GTK4/WebKitGTK desktop viewer with command-line and file-picker opening, live reload, and external-link handling.
- GFM rendering with sanitized HTML, GitHub Light/Dark themes, language-aware highlighting, Mermaid Tiny, and relative/remote image support.
- HTML export with inline theme CSS, copied local image assets, and the Mermaid runtime as a conditional sibling asset.
- Initial Linux performance measurements and budgets for typical, large, and Mermaid documents.

### Fixed

- Defer the initial file-picker request until the viewer window has been presented.
