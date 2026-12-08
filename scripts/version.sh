#!/usr/bin/env bash
# Prints kit's version: the `version` in Cargo.toml's [package] table.
# With an argument (`vX.Y.Z` or `X.Y.Z`), also checks that Cargo.lock agrees
# and that the version is that one; exits 1 otherwise.
#
#   scripts/version.sh            # 0.1.0
#   scripts/version.sh v0.1.0     # 0.1.0, or an error
set -euo pipefail

cd "$(dirname "$0")/.."

version=$(awk '
    /^\[/ { in_pkg = ($0 == "[package]"); next }
    in_pkg && /^version[[:space:]]*=/ { gsub(/^version[[:space:]]*=[[:space:]]*"|".*$/, ""); print; exit }
' Cargo.toml)
[ -n "$version" ] || { echo "error: no [package] version in Cargo.toml" >&2; exit 1; }

if [ $# -gt 0 ]; then
    want=${1#v}
    if [ "$version" != "$want" ]; then
        echo "error: Cargo.toml says $version, expected $want" >&2
        exit 1
    fi
    locked=$(awk '
        /^\[\[package\]\]/ { name = "" }
        /^name = "kit"$/ { name = "kit" }
        name == "kit" && /^version = / { gsub(/^version = "|"$/, ""); print; exit }
    ' Cargo.lock)
    if [ "$locked" != "$want" ]; then
        echo "error: Cargo.lock says kit $locked, expected $want (run cargo check)" >&2
        exit 1
    fi
fi
echo "$version"
