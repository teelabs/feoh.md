# feoh.md

> Fe(OH)₃ in the name, Rust in the compiler, Markdown in the beaker. Add a little GitHub Flavored Markdown and Mermaid, then let the precipitate settle into a readable preview.

**feoh.md** is a small Linux Markdown viewer written in Rust. It opens a file from the command line or a GTK file picker, renders GitHub-style Markdown in WebKitGTK, and exports a self-contained HTML document with local images copied beside it.

## MVP features

- GitHub Flavored Markdown tables, task lists, strikethrough, autolinks, and footnotes.
- GitHub Light and Dark styling, with an OS-derived default and an in-app override.
- Language-aware code highlighting through Comrak and Syntect.
- Mermaid Tiny diagrams for its supported diagram types, with a 64 KiB source and 500 edge limit. The runtime is only loaded for documents containing Mermaid.
- Sanitized embedded HTML.
- Relative local images and remote images in preview. HTML export copies recognized local images into a sibling `_assets` folder, leaves remote image URLs remote, and retains alt text for missing or unsupported local images.
- Reload while editing, and open links in the system browser.
- The window title shows the current filename followed by **FeOH.md**.

## Run

System dependencies (GTK 4.20+ and WebKitGTK 6):

```sh
sudo apt install pkg-config libgtk-4-dev libwebkitgtk-6.0-dev
cargo run -- README.md
```

This launches the `feoh` executable. To build it directly:

```sh
cargo build --release
./target/release/feoh README.md
```

Run without a path to open the file picker:

```sh
cargo run
```

Choose **Export HTML** to write an HTML file and, when needed, a sibling `<name>_assets/` directory. Export copies local image files referenced by the Markdown, including paths outside the Markdown directory. Mermaid diagrams are supported by the vendored Mermaid Tiny 12.3 runtime; see [its license](assets/vendor/mermaid-tiny-LICENSE.txt).

## Build and checks

```sh
cargo fmt --check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## Performance

The MVP will measure cold start, first render, and idle memory on Linux, including WebKit subprocesses. Numeric budgets will be set from prototype measurements and recorded here before optimization work is considered complete.

## Project notes

- [Glossary](GLOSSARY.md)
- [Rendering stack decision](docs/adr/0001-rendering-stack.md)
- [Performance baseline and budgets](docs/performance.md)
- [Changelog](CHANGELOG.md)

## Install a release

Download the x86_64 tarball or Debian package from the [GitHub Releases](https://github.com/teelabs/feoh.md/releases) page. Verify downloads with `sha256sum -c SHA256SUMS`.

The Debian package is built on Debian Forky and requires GTK 4.20 or newer, WebKitGTK 6, and the shared-library ABIs listed by the package. Debian Trixie does not meet the GTK minimum. Debian-derived systems are supported only when they provide these package versions and compatible runtime ABIs; distribution family alone does not guarantee compatibility. Ubuntu 26.04 meets the GTK minimum and provides WebKitGTK 6.

The tarball has no bundled GTK or WebKitGTK libraries. Install those host dependencies through your distribution, extract the archive, and run `./feoh [Markdown-file]`.
