# Linux release process

## Current viewer

Push a `servo-vX.Y.Z` tag matching the version in
`app/Cargo.toml` to run the release workflow.
The workflow checks and builds the viewer, exercises its X11 interactions,
and publishes Ubuntu 26.04-built Linux x86_64 Debian and archive packages with checksums. It
does not trigger the historic GTK workflow below. Other distribution and
architecture compatibility has not been verified. The archive requires a
compatible graphical session, Vulkan/WGPU graphics stack, and system font and
runtime libraries. An XDG desktop portal supports parented file dialogs.

## Historic GTK viewer

Push a `vX.Y.Z` tag matching the package version in `Cargo.toml` to run `.github/workflows/release.yml`. A mismatch fails before publication. The workflow runs formatting, Clippy, tests, and an optimized build, then publishes the x86_64 tarball, Debian package, checksums, and generated release notes.

The tarball depends on host GTK 4.20+ and WebKitGTK 6. The Debian package declares these runtime dependencies and derives other shared-library requirements from the executable. Debian package compatibility is defined by those package versions and ABI requirements, not by Debian derivation. Debian Trixie GTK is below the minimum; Debian Forky is the package build target.

Before tagging, verify the intended version in `Cargo.toml`, run the CI checks from README, and ensure release notes are ready. Do not create a tag until the release is authorized.

## Historic GTK compatibility matrix

The release is x86_64 only. The tarball and `.deb` need GTK 4.20 or newer, WebKitGTK 6, and compatible shared-library ABIs. The `.deb` additionally requires `libc6 >= 2.34`, `libgcc-s1 >= 4.2`, and `libglib2.0-0t64 >= 2.54.0`; see the package's `Depends` field for its exact requirements. “Meets package criteria” below means the distro's current standard repositories provide the needed GTK/WebKitGTK generation and the x86_64 runtime requirements appear viable. It does not imply that every desktop, derivative, or point release has been tested.

| Distribution release | GTK package in current repositories | WebKitGTK 6 | Result for v0.2.0 | Notes |
| --- | --- | --- | --- | --- |
| Debian 12 Bookworm | 4.8.3 | Not relevant to GTK cutoff | Incompatible | GTK is below 4.20. |
| Debian 13 Trixie | 4.18.6 | Available generation does not change GTK result | Incompatible | GTK is below 4.20; `.deb` dependency rejects it. |
| Debian Forky | 4.24.1 | Yes | Meets package criteria | `.deb` is built on Forky; this is the closest tested package environment. |
| Ubuntu 22.04 LTS | Below 4.20 | No supported WebKitGTK 6 package baseline | Incompatible | GTK below 4.20. |
| Ubuntu 24.04 LTS | 4.14.2 (4.14.5 updates) | No supported WebKitGTK 6 baseline | Incompatible | GTK below 4.20. |
| Ubuntu 25.10 and earlier | Below 4.20 in supported release baselines | WebKitGTK 6 exists in some releases | Incompatible by GTK baseline | Includes 22.04, 24.04, and 25.10; GTK is below the required minimum. |
| Ubuntu 26.04 LTS | 4.22.2 | Yes | Meets package criteria; user-tested | The first Ubuntu release in this check that meets the GTK minimum. |
| Fedora 42 and earlier | Below 4.20 in release baseline | Varies | Incompatible by GTK baseline | Fedora 43 is the first verified Fedora release at the 4.20 GTK floor. |
| Fedora 43 | 4.20.2 | Yes (`webkitgtk6.0`) | Meets package criteria | First Fedora release in this check at the GTK 4.20 floor; RPMs are not installable with `dpkg`. [Fedora 43 package](https://packages.fedoraproject.org/pkgs/gtk4/gtk4/fedora-43.html). |
| Fedora 44 | 4.22.5 | Yes (`webkitgtk6.0`) | Meets package criteria | RPMs are not installable with `dpkg`; use the tarball. |
| Fedora 45 | 4.24.2 | Yes (`webkitgtk6.0`) | Meets package criteria | RPMs are not installable with `dpkg`; use the tarball. |
| Arch Linux (current rolling) | 4.24.2 | 6.0 package available | Meets package criteria | Rolling packages change; check current repositories and shared-library requirements. |
| Alpine Linux (musl) | Varies | Varies | Not compatible with these binaries | Published artifacts target glibc x86_64, not musl. A source build against Alpine's GTK/WebKit stack is separate and unverified. |

The word “incompatible” here is about the published v0.2.0 binaries under the stated package versions. It does not mean the application source could never be built on those systems. For any unlisted distribution, check for GTK 4.20+, WebKitGTK 6, glibc 2.34+, GLib 2.54+, and the remaining dependencies in the `.deb` metadata. The `.deb` itself is for Debian-family package managers; other distributions should use the tarball only if its runtime requirements are met.

Package data checked 2026-12-20 (America/Sao_Paulo): [Debian GTK package versions](https://packages.debian.org/search?keywords=libgtk-4-1), [Ubuntu 24.04 GTK](https://packages.ubuntu.com/noble/libgtk-4-1), [Ubuntu 26.04 GTK](https://packages.ubuntu.com/resolute/libgtk-4-1), [Fedora GTK](https://packages.fedoraproject.org/pkgs/gtk4/gtk4/), [Fedora WebKitGTK 6](https://packages.fedoraproject.org/pkgs/webkitgtk/webkitgtk6.0/), [Fedora 43 GTK](https://packages.fedoraproject.org/pkgs/gtk4/gtk4/fedora-43.html), [Fedora 45 GTK](https://packages.fedoraproject.org/pkgs/gtk4/gtk4/fedora-45-updates.html), [Ubuntu 25.10 GTK](https://packages.ubuntu.com/questing/libgtk-4-1), [Arch GTK](https://security.archlinux.org/package/gtk4), [Arch WebKitGTK 6](https://archlinux.org/packages/extra/x86_64/webkitgtk-6.0/).

## Making distribution easier

A Flatpak build is the best fit for broader Linux desktop availability. It can ship FeOH against a pinned GNOME runtime containing the GTK and WebKitGTK stack, so host distributions do not need to provide GTK 4.20 and WebKitGTK 6 themselves. Users still need a compatible Flatpak installation, a supported CPU architecture, and a working graphical session; this is broad distro portability, not compatibility with literally every Linux system. Flatpak also introduces sandbox filesystem and external-link permissions that must be configured and tested for opening local Markdown and exporting HTML. GNOME describes Flatpak as its preferred app distribution framework and notes that apps run against a selected runtime. [GNOME Flatpak guidance](https://developer.gnome.org/documentation/introduction/flatpak.html), [Flatpak runtimes](https://docs.flatpak.org/en/latest/available-runtimes.html).

An AppImage can bundle more dependencies, but it does not make this WebKitGTK application universally portable: WebKitGTK helpers, graphics/system integration, and glibc compatibility remain host-sensitive. Its own ecosystem recommends building on the oldest supported system and retaining host requirements for core desktop libraries. [AppImage concepts](https://docs.appimage.org/introduction/concepts.html), [Tauri AppImage notes on WebKitGTK](https://v2.tauri.app/distribute/appimage/).


## Historic GTK compatibility matrix

The published v0.2.0 artifacts target x86_64 and require GTK 4.20 or newer, WebKitGTK 6, and compatible glibc system libraries. The Debian package declares GTK and WebKitGTK minimums and derives its remaining runtime dependencies from the built executable. “Meets package criteria” means the listed repositories provide the required GTK and WebKitGTK generation. It does not imply every derivative or desktop configuration has been tested.

| Distribution | GTK package version checked | GTK/WebKitGTK result | Notes |
| --- | --- | --- | --- |
| Debian 12 Bookworm | 4.8.3 | Incompatible | GTK is below 4.20. |
| Debian 13 Trixie | 4.18.6 | Incompatible | GTK is below 4.20. |
| Debian Forky | 4.24.0+ds-2 | Meets package criteria | This is the Debian package build environment. |
| Ubuntu 22.04 LTS | Below 4.20 | Incompatible | GTK is below the minimum. |
| Ubuntu 24.04 LTS | 4.14.x | Incompatible | GTK is below the minimum. |
| Ubuntu 26.04 LTS | 4.22.2 | Meets package criteria | Package repository version checked. |
| Fedora 43 | 4.20.x | Meets package criteria | The `webkitgtk6.0` package is available. Use the tarball because Fedora uses RPM. |
| Fedora 44 | 4.22.5 | Meets package criteria | The `webkitgtk6.0` package is available. Use the tarball because Fedora uses RPM. |
| Fedora 45 | 4.24.2 | Meets package criteria | The `webkitgtk6.0` package is available. Use the tarball because Fedora uses RPM. |
| Arch Linux rolling | 4.24.2 | Meets package criteria | `webkitgtk-6.0` is available. Rolling package versions change. |
| Alpine Linux | Varies | Incompatible artifacts | Published binaries target glibc, not musl. Source compatibility has not been verified. |

For distributions not listed here, check the installed GTK, WebKitGTK, architecture, and shared-library ABI requirements against the package metadata. These compatibility notes describe package availability, not complete platform validation.

Package versions were checked on 2026-12-22 using [Debian Forky GTK](https://packages.debian.org/forky/libgtk-4-1), [Ubuntu 26.04 GTK](https://packages.ubuntu.com/resolute/libgtk-4-1), [Fedora GTK packages](https://packages.fedoraproject.org/pkgs/gtk4/gtk4/), and [Arch GTK](https://archlinux.org/packages/extra/x86_64/gtk4/) and [WebKitGTK](https://archlinux.org/packages/extra/x86_64/webkitgtk-6.0/).

## Historic GTK distribution notes

A Flatpak package could provide a pinned GTK and WebKitGTK runtime across more Linux distributions. Local file access and opening external links would need explicit portal permissions and testing. An AppImage would still depend on host graphics integration, WebKitGTK helper behavior, and compatible system libraries. Neither format has been implemented or validated for FeOH.
