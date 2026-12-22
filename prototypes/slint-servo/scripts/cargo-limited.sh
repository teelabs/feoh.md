#!/usr/bin/env bash
set -euo pipefail

minimum_memory_kib=$((5 * 1024 * 1024))
minimum_cpus=2

warn_and_exit() {
    printf 'WARNING: %s Cargo was not started.\n' "$1" >&2
    exit 1
}

if (($# == 0)); then
    warn_and_exit "Usage: cargo-limited.sh <cargo arguments...>."
fi
if [[ ! -r /proc/meminfo || ! -r /proc/self/cgroup ]]; then
    warn_and_exit "Linux memory limits could not be inspected."
fi
for command_name in nproc taskset nice ionice cargo; do
    command -v "$command_name" >/dev/null 2>&1 || warn_and_exit "Required command '$command_name' is unavailable."
done

available_memory_kib=$(awk '/^MemAvailable:/ { print $2; exit }' /proc/meminfo)
[[ "$available_memory_kib" =~ ^[0-9]+$ ]] || warn_and_exit "Available RAM could not be read."

cgroup_path="/sys/fs/cgroup$(awk -F: '$1 == "0" { print $3; exit }' /proc/self/cgroup)"
if [[ -r "$cgroup_path/memory.max" && -r "$cgroup_path/memory.current" ]]; then
    memory_limit=$(<"$cgroup_path/memory.max")
    memory_current=$(<"$cgroup_path/memory.current")
    if [[ "$memory_limit" =~ ^[0-9]+$ && "$memory_current" =~ ^[0-9]+$ ]]; then
        cgroup_available_kib=$(( (memory_limit - memory_current) / 1024 ))
        ((cgroup_available_kib < 0)) && cgroup_available_kib=0
        ((cgroup_available_kib < available_memory_kib)) && available_memory_kib=$cgroup_available_kib
    fi
fi

available_cpus=$(nproc)
[[ "$available_cpus" =~ ^[0-9]+$ ]] || warn_and_exit "Available CPU count could not be read."
((available_memory_kib >= minimum_memory_kib)) || warn_and_exit "Only $((available_memory_kib / 1024)) MiB RAM is available; at least 5120 MiB is required."
((available_cpus >= minimum_cpus)) || warn_and_exit "Only $available_cpus logical CPUs are available; at least $minimum_cpus are required."

affinity=$(taskset -pc "$$") || warn_and_exit "CPU affinity could not be inspected."
allowed_cpus=${affinity##*: }
first_cpu=${allowed_cpus%%,*}
first_cpu=${first_cpu%%-*}
[[ "$first_cpu" =~ ^[0-9]+$ ]] || warn_and_exit "An available CPU could not be selected."

printf 'Build resources: %s MiB available RAM, %s logical CPUs. Limiting Cargo to one CPU/job at low priority.\n' \
    "$((available_memory_kib / 1024))" "$available_cpus" >&2
exec nice -n 10 ionice -c 2 -n 7 taskset -c "$first_cpu" env CARGO_BUILD_JOBS=1 cargo "$@"
