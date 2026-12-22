#!/usr/bin/env bash
set -euo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
prototype_dir=$(cd -- "$script_dir/.." && pwd)
printf '%s\n' 'Building the iteration executable into target/release; this is not an optimized release build.' >&2
export RUSTC_WORKSPACE_WRAPPER="$script_dir/rustc-iteration.sh"
exec "$script_dir/cargo-limited.sh" build --release --manifest-path "$prototype_dir/Cargo.toml" --bin feoh-slint-servo "$@"
