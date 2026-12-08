#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mode="${1:-debug}"
if [[ "$mode" == native ]]; then
    # The flavour: `proton` (the default) or `axion`, which builds the Rust
    # library with `--features axion`. Each flavour gets its own bindings,
    # native libraries and host library (for the JVM unit tests).
    flavour="${2:-proton}"
    case "$flavour" in
        proton) features=bindgen ;;
        axion) features=bindgen,axion ;;
        *) echo "Unknown flavour: $flavour" >&2; exit 2 ;;
    esac
    out="android/app/build/generated/$flavour"
    target_dir="${CARGO_TARGET_DIR:-target}"
    cargo build -p pg-mobile --features "$features" --locked
    mkdir -p "$out/host"
    cp "$target_dir/debug/libpg_mobile.so" "$out/host/libpg_mobile.so"
    cargo run -p pg-mobile --features "$features" --bin pg-bindgen --locked -- generate \
        --library "$out/host/libpg_mobile.so" --language kotlin \
        --no-format --out-dir "$out/uniffi"
    IFS=',' read -r -a abis <<< "${PG_ANDROID_ABIS:-arm64-v8a,x86_64}"
    targets=()
    for abi in "${abis[@]}"; do
        case "$abi" in arm64-v8a|x86_64) targets+=(-t "$abi") ;;
            *) echo "Unsupported PG_ANDROID_ABIS entry: $abi" >&2; exit 2 ;;
        esac
    done
    # Optimized native code: unoptimized async Rust is slow and uses far more
    # stack than the JVM threads that call into it provide.
    ndk_features=()
    if [[ "$flavour" == axion ]]; then ndk_features=(--features axion); fi
    cargo ndk "${targets[@]}" --platform 31 \
        -o "$out/jniLibs" build -p pg-mobile --lib --locked --release "${ndk_features[@]}"
elif [[ "$mode" == debug || "$mode" == check ]]; then
    if [[ "$mode" == check ]]; then
        android/gradlew -p android testProtonDebugUnitTest testAxionDebugUnitTest \
            lintProtonDebug lintAxionDebug assembleProtonDebug assembleAxionDebug
    else
        android/gradlew -p android assembleProtonDebug assembleAxionDebug
    fi
else
    echo "Usage: $0 [native [proton|axion]|debug|check]" >&2
    exit 2
fi
