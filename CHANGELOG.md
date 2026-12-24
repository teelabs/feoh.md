# Changelog

All notable changes to feoh.md are documented here.

## [Unreleased]

### Added

- Add a separate Linux x86_64 release workflow for the Slint/Servo viewer.
- Add a persistent five-file recent list to the Slint/Servo Open menu, plus guarded file-picker and HTML-export interactions with visible export status.
- Add a local Cargo helper that checks minimum memory and CPU availability and limits compilation to one CPU/job at reduced priority.
- Polish the Slint/Servo TOC and settings popover, and replace toolbar and copy symbols with consistent outline icons.
- Add Open and theme controls, Ctrl+O file opening, and an HTML export menu to the Slint/Servo prototype.
- Add persistent H1–H6 navigation and button settings, resettable zoom controls, GitLab/VS Code/Obsidian rendering presets, and code-copy buttons to the Slint/Servo prototype.
- Add representative CommonMark, GFM, and FeOH renderer fixtures, with GFM tagfilter support that retains HTML sanitization.
- Document Linux distribution compatibility ranges and packaging portability options.
- Add automated Linux release packages and installation documentation.
- Add an isolated Slint + Servo feasibility prototype that uses FeOH's existing HTML renderer.

- Initial Linux GTK4/WebKitGTK desktop viewer with command-line and file-picker opening, live reload, and external-link handling.
- GFM rendering with sanitized HTML, GitHub Light/Dark themes, language-aware highlighting, Mermaid Tiny, and relative/remote image support.
- HTML export with inline theme CSS, copied local image assets, and the Mermaid runtime as a conditional sibling asset.
- Initial Linux performance measurements and budgets for typical, large, and Mermaid documents.

### Changed

- Add a resource-limited iteration build for Slint/Servo UI work.

- Align Focus Stage controls and affordances, clarify the TOC label, remove the redundant reading-view label, and place the blank footer divider at its top edge.
- Match the Slint/Servo shell to the approved Focus Stage layout, with system-driven shell colors, compact segmented settings, and a blank footer.
- Apply the System appearance consistently from first launch across the Slint shell and Servo preview.
- Name the executable `feoh`, brand the window `FeOH.md`, and show the open filename in its title.
- Follow the desktop color-scheme preference for the default theme and update the preview when it changes.

### Fixed

- Restore the Debian package alongside the archive and document the current application.

- Record command-line files in recents, open the picker in the current document's folder, and parent file dialogs to the Servo viewer.
- Show document scrollbars, follow the active table-of-contents entry, and forward preview cursor changes in the Servo viewer.
- Render supported Mermaid diagrams in the Servo preview using local rasterization.
- Preserve embedded Mermaid scripts when adding ordered-list markers in the Servo viewer.

- Match the Slint theme menu to the shell popovers and refine toolbar icon balance.

- Standardize Slint/Servo shell icon sizing and visual centering, including the Open folder glyph.
- Fix toolbar icon sizing and padding, zoom-reset hover feedback, Settings cog shape, and the code-copy hover state.
- Mark the standalone Servo embedding example as ignored in module docs because it depends on the binary UI crate.
- Match the Slint toolbar button colors and outline icons to the approved Focus Stage prototype, and render the code-copy icon consistently in Servo.
- Resolve the Slint/Servo shell palette from the platform at startup so system colors and controls agree on first launch.
- Keep the renderer copy control fixed in size and alignment, with copied feedback matching the active shell's TOC selection.
- Keep plain and highlighted code blocks visible across Slint/Servo themes, with readable surfaces in the preview and export.
- Fix ordered-list numbering in the Slint/Servo prototype and cover multi-item lists with non-default starts.

- Release the current-document borrow before rerendering after a GTK theme change.
- Defer the initial file-picker request until the viewer window has been presented.
- Expand the WebView into the remaining window area so rendered Markdown is visible.

## [0.6.5] - 2026-12-23

### Changed

- Apply the FeOH.md logo to the application and desktop launcher, and update the repository artwork.
