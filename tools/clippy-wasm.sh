#!/bin/bash
# Gate: nothing that traps on wasm (std clocks, std::env::temp_dir, thread::sleep...)
# may be reachable from the graph Brasa ships to the web.
#
# It lints with clippy::disallowed_methods / disallowed_types, whose list lives in the
# root clippy.toml. Scope: every WORKSPACE crate in the wasm32 dependency graph of
# makepad-widgets (what a Brasa web app links). `check_vj_wasm_time.sh` is the upstream
# gate for the web demos; this one is the small, fast one for the widget stack.
#
# Exit: 0 green · 1 a disallowed call exists · 75 could not be checked (see ESTADO line).
# Mutation (19-12-2026): adding `let _ = std::time::SystemTime::now();` to
# platform/src/os/web/web.rs without #[allow] -> exit 1 (see BRASA-V4-PARCHES.md).
set -uo pipefail
repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo_root" || exit 75
nv() { echo "ESTADO: no-verificado motivos=$1"; exit 75; }

rustup target list --installed 2>/dev/null | grep -q '^wasm32-unknown-unknown$' \
    || nv entorno-incompleto:falta-target-wasm32
cargo clippy --version >/dev/null 2>&1 || nv entorno-incompleto:sin-clippy

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$repo_root/target/clippy-wasm-gate}"
# `{f}` gives the features cargo really resolved for this graph. Linting each crate with its own
# defaults would flag native-only code (XR, video sinks) that no web build compiles.
tree=$(cargo tree -p makepad-widgets --target wasm32-unknown-unknown -e normal --prefix none \
    --format '{p}|{f}' 2>/dev/null) || nv sin-veredicto:cargo-tree-fallo
# Only real workspace members: vendored third-party crates live under the same folder
# but are not members and cannot be selected with -p features.
members=$(cargo metadata --format-version 1 --no-deps --offline 2>/dev/null \
    | grep -oE '"name":"[^"]+","version"' | sed -E 's/"name":"([^"]+)".*/|\1|/' | tr -d '\n') \
    || nv sin-veredicto:cargo-metadata-fallo
[[ -n "$members" ]] || nv sin-veredicto:cargo-metadata-vacio
args=()
feature_args=()
seen='|'
# cargo prints Windows paths with backslashes; compare in forward-slash form.
root_fwd=$(cd "$repo_root" && pwd -W 2>/dev/null || pwd)
root_fwd=${root_fwd//\\//}
while IFS='|' read -r pkgfull features; do
    pkg=${pkgfull%% *}
    rest=${pkgfull##* }   # the "(path)" is always the last field, after an optional "(proc-macro)"
    rest=${rest//\\//}
    [[ "$rest" == "(${root_fwd}/"* ]] || continue
    [[ "$members" == *"|$pkg|"* ]] || continue
    features=${features// (*)/}
    if [[ -n "$features" ]]; then
        IFS=',' read -r -a fs <<< "$features"
        for f in "${fs[@]}"; do feature_args+=("$pkg/$f"); done
    fi
    [[ "$seen" != *"|$pkg|"* ]] || continue
    seen="$seen$pkg|"
    args+=(-p "$pkg")
done <<< "$tree"
[[ ${#args[@]} -gt 0 ]] || nv sin-veredicto:ningun-crate-del-workspace-en-el-grafo
echo "clippy-wasm: ${#args[@]} crates: ${seen//|/ }"

out=$(cargo clippy "${args[@]}" --lib --keep-going --no-default-features --features "$(IFS=,; echo "${feature_args[*]}")" \
    --target wasm32-unknown-unknown --no-deps -- \
    -A clippy::all -D clippy::disallowed_types -D clippy::disallowed_methods 2>&1)
rc=$?
echo "$out" | grep -E "^(error|warning: unused)|-->|disallowed" | head -80
if [[ $rc -eq 0 ]]; then echo "OK: sin llamadas prohibidas en wasm"; exit 0; fi
if echo "$out" | grep -q "clippy::disallowed"; then exit 1; fi
echo "$out" | tail -15
nv sin-veredicto:clippy-fallo-sin-lint
