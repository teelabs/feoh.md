# feoh.md

> Fe(OH)₃ in the name, Rust in the compiler, Markdown in the beaker.

**feoh.md** is a Linux Markdown viewer written in Rust.

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/5fa335de646b0b0ef22f7dc500810da78354e6df/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev/)

## Features

- GitHub Flavored Markdown tables, task lists, strikethrough, autolinks, and footnotes.
- GitHub, GitLab, VS Code, and Obsidian light and dark document themes, with a system default.
- Language-aware code highlighting and Copy controls.
- Mermaid diagrams in the preview for syntax supported by the native renderer; unsupported or oversized diagrams fall back to source. Exported HTML uses the bundled Mermaid Tiny runtime.
- Sanitized embedded HTML, local and remote preview images, and external links opened in the system browser.
- Heading navigation, zoom controls, persistent settings, and a five-file recent list.
- HTML export with local images copied into a sibling assets directory.

## Install and run

Download the Linux x86_64 Debian package or archive from [GitHub Releases](https://github.com/teelabs/feoh.md/releases). Verify the downloads with `sha256sum -c SHA256SUMS`. To install the Debian package and open a document:

```sh
sudo apt install ./feoh_0.6.4_amd64.deb
feoh path/to/document.md
```

The packages are built on Ubuntu 26.04. Extract the archive and run `./feoh-slint-servo path/to/document.md` if you prefer not to install the Debian package. The Debian package upgrades the earlier `feoh` package. With the Debian package, running `feoh` without a file opens the included feature showcase.

The application requires a compatible graphical session, Vulkan/WGPU graphics
stack, fontconfig, FreeType, libxkbcommon-x11, libstdc++, zlib, and other host
runtime libraries. Other distributions and architectures have not
been verified. An XDG desktop portal supports parented file dialogs.

Use **Open** or Ctrl+O to choose another file, and **Export** or Ctrl+X to open
the HTML export menu. See the [viewer guide](app/README.md)
for build instructions, resource-limited local commands, and feature limits.

## Earlier version

The original GTK/WebKitGTK executable and its earlier packages remain
available in the repository and release history. Its source build requires GTK
4.20+ and WebKitGTK 6:

```sh
cargo run -- README.md
```

See the [release guide](docs/releasing.md) for both release workflows.

## Project notes

- [Glossary](GLOSSARY.md)
- [Rendering stack decision](docs/adr/0001-rendering-stack.md)
- [Performance baseline and budgets](docs/performance.md)
- [Changelog](CHANGELOG.md)
