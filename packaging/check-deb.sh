#!/usr/bin/env bash
set -euo pipefail
package="$(realpath "$1")"
old_package_dir="$(mktemp -d)"
trap 'rm -rf "$old_package_dir"' EXIT
curl -fsSL --retry 3 -o "$old_package_dir/feoh_0.2.0_amd64.deb" https://github.com/teelabs/feoh.md/releases/download/v0.2.0/feoh_0.2.0_amd64.deb
echo "5aa82d1afdc5ae7ff033b151918b52481ddee0f1104ca6d1132ad0bfac2d2516  $old_package_dir/feoh_0.2.0_amd64.deb" | sha256sum -c -
docker run --rm -i -v "$(dirname "$package"):/packages:ro" -e DEBIAN_FRONTEND=noninteractive -e PACKAGE="$(basename "$package")" ubuntu:26.04 bash -eux <<'CONTAINER'
apt-get update
apt-get install -y "/packages/$PACKAGE"
for lib in libvulkan.so.1 libEGL.so.1 libGL.so.1 libX11.so.6 libX11-xcb.so.1 libxcb.so.1 libwayland-client.so.0 libwayland-egl.so.1 libxkbcommon.so.0 libxkbcommon-x11.so.0; do
  ldconfig -p | grep -Fq "$lib" || { echo "Missing runtime library: $lib" >&2; exit 1; }
done
apt-get install -y xvfb xauth openbox mesa-vulkan-drivers xdotool dbus-x11
xvfb-run -a -s "-screen 0 1600x900x24" dbus-run-session -- bash -c '
  openbox >/dev/null 2>&1 & wm=$!
  printf "# Package test\n" > /tmp/feoh-package-test.md
  SLINT_WGPU_CPU=1 SLINT_SERVO_FORCE_SOFTWARE=1 feoh /tmp/feoh-package-test.md >/tmp/feoh.log 2>&1 & app=$!
  trap "kill $app $wm 2>/dev/null || true" EXIT
  wait_for_window() {
    for attempt in $(seq 1 60); do
      kill -0 "$app" || { cat /tmp/feoh.log; return 1; }
      if xdotool search --onlyvisible --name "$1" >/dev/null 2>&1; then return 0; fi
      sleep 1
    done
    cat /tmp/feoh.log
    return 1
  }
  wait_for_window feoh-package-test.md
  kill "$app"
  wait "$app" || true
  SLINT_WGPU_CPU=1 SLINT_SERVO_FORCE_SOFTWARE=1 feoh >/tmp/feoh.log 2>&1 & app=$!
  wait_for_window markdown-feature-showcase.md
'
CONTAINER
docker run --rm -i -v "$(dirname "$package"):/packages:ro" -v "$old_package_dir:/old:ro" -e DEBIAN_FRONTEND=noninteractive -e PACKAGE="$(basename "$package")" ubuntu:26.04 bash -eux <<'CONTAINER'
apt-get update
apt-get install -y /old/feoh_0.2.0_amd64.deb
apt-get install -y "/packages/$PACKAGE"
test "$(dpkg-query -W -f='${Version}' feoh)" = "$(dpkg-deb -f "/packages/$PACKAGE" Version)"
test -x /usr/lib/feoh/feoh
grep -Fx 'Exec=feoh %f' /usr/share/applications/feoh.md.desktop
CONTAINER
