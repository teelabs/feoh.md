#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 3 ]]; then
  echo "Usage: $0 RELEASE_DIRECTORY VERSION OUTPUT_DIRECTORY" >&2
  exit 2
fi

source_dir="$(realpath "$1")"
version="$2"
output_dir="$(realpath -m "$3")"
root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
pkg="$work/debian/feoh"
mkdir -p "$pkg/DEBIAN" "$pkg/usr/bin" "$pkg/usr/lib/feoh" "$pkg/usr/share/applications" "$pkg/usr/share/pixmaps" "$pkg/usr/share/doc/feoh" "$pkg/usr/share/feoh/examples" "$work/debian" "$output_dir"
install -m 755 "$source_dir/feoh-slint-servo" "$pkg/usr/lib/feoh/feoh"
cat > "$pkg/usr/bin/feoh" <<'EOF'
#!/bin/sh
if [ "$#" -eq 0 ]; then
  set -- /usr/share/feoh/examples/markdown-feature-showcase.md
fi
exec /usr/lib/feoh/feoh "$@"
EOF
chmod 755 "$pkg/usr/bin/feoh"
install -m 644 "$root/packaging/feoh.md.desktop" "$pkg/usr/share/applications/feoh.md.desktop"
install -m 644 "$root/assets/branding/feoh-icon.png" "$pkg/usr/share/pixmaps/feoh.png"
install -m 644 "$source_dir/examples/markdown-feature-showcase.md" "$source_dir/examples/preview-sample.svg" "$pkg/usr/share/feoh/examples/"
for notice in LICENSE THIRD_PARTY_NOTICES.md THIRD-PARTY-LICENSES.txt SLINT-ROYALTY-FREE-LICENSE.md MERMAID-TINY-LICENSE.txt MERMAID-TINY-NOTICE.md mermaid-svg-LICENSE.txt; do
  install -m 644 "$source_dir/$notice" "$pkg/usr/share/doc/feoh/$notice"
done
cat > "$work/debian/control" <<'EOF'
Source: feoh
Section: utils
Priority: optional
Maintainer: Teelabs
Standards-Version: 4.7.0

Package: feoh
Architecture: amd64
Description: Markdown viewer
EOF
shlibs="$(cd "$work" && dpkg-shlibdeps -O -e debian/feoh/usr/lib/feoh/feoh | sed 's/^shlibs:Depends=//')"
cat > "$pkg/DEBIAN/control" <<EOF
Package: feoh
Version: $version
Section: utils
Priority: optional
Architecture: amd64
Maintainer: Teelabs
Depends: $shlibs, libvulkan1, libegl1, libgl1, libx11-6, libx11-xcb1, libxcb1, libwayland-client0, libwayland-egl1, libxkbcommon0, libxkbcommon-x11-0
Recommends: xdg-desktop-portal
Description: Markdown viewer
 View Markdown documents with navigation, themes and HTML export.
EOF
dpkg-deb --build --root-owner-group --threads-max=1 -Zgzip -z1 "$pkg" "$output_dir/feoh_${version}_amd64.deb"
