#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
cargo fmt --all -- --check
# The Proton build (default features) and the Axion build (`axion`, in --all-features).
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --all-features --locked
# The Proton build contains no Axion code.
for crate in pg-desktop pg-mobile pg-cli; do
    if cargo tree -e features -p "$crate" --locked | grep -q axion-client; then
        echo "The default build of $crate depends on axion-client" >&2
        exit 1
    fi
done
