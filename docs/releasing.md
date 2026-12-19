# Linux release process

Push a `vX.Y.Z` tag matching the package version in `Cargo.toml` to run `.github/workflows/release.yml`. A mismatch fails before publication. The workflow runs formatting, Clippy, tests, and an optimized build, then publishes the x86_64 tarball, Debian package, checksums, and generated release notes.

The tarball depends on host GTK 4.20+ and WebKitGTK 6. The Debian package declares these runtime dependencies and derives other shared-library requirements from the executable. Debian package compatibility is defined by those package versions and ABI requirements, not by Debian derivation. Debian Trixie GTK is below the minimum; Debian Forky is the package build target.

Before tagging, verify the intended version in `Cargo.toml`, run the CI checks from README, and ensure release notes are ready. Do not create a tag until the release is authorized.
