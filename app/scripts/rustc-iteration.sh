#!/usr/bin/env bash
set -euo pipefail

rustc_path=$1
shift
crate_name=
previous=
for argument in "$@"; do
    if [[ "$previous" == --crate-name ]]; then
        crate_name=$argument
        break
    fi
    previous=$argument
done

case "$crate_name" in
    feoh_slint_servo|feoh-slint-servo)
        exec "$rustc_path" "$@" -C opt-level=0 -C lto=off
        ;;
    *)
        exec "$rustc_path" "$@"
        ;;
esac
