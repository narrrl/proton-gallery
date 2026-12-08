#!/usr/bin/env python3
"""Build a signed APK with credentials kept outside the checkout.

The testing variant (a separate app, "Proton Gallery Testing") is signed with
the testing key; --release builds the store variant with the release key.
--flavour axion builds the Axion build instead of the Proton one.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--release", action="store_true", help="Build the release variant with the release key")
    parser.add_argument("--signing-config", type=Path, default=None,
                        help="Signing profile (default: ~/Keys/proton-gallery/testing.json, or release.json with --release)")
    parser.add_argument("--instrumentation", action="store_true", help="Also build isolated on-device checks")
    parser.add_argument("--abis", choices=["arm64-v8a", "x86_64", "arm64-v8a,x86_64"],
                        default="arm64-v8a,x86_64", help="Native architectures to build and package")
    parser.add_argument("--check", action="store_true", help="Run host Android interaction/bridge tests and debug lint")
    parser.add_argument("--flavour", choices=["proton", "axion"], default="proton",
                        help="proton (the default), or the Axion build for self-hosted Axion servers")
    args = parser.parse_args()
    if args.release and args.instrumentation:
        parser.error("--instrumentation applies to the testing variant only")
    default = "release.json" if args.release else "testing.json"
    profile = (args.signing_config or Path.home() / "Keys/proton-gallery" / default).expanduser().resolve()
    if not profile.is_file():
        parser.error(f"Signing profile does not exist: {profile}")
    if os.name == "posix" and profile.stat().st_mode & 0o077:
        parser.error("Signing profile must be readable only by its owner (mode 600)")
    config = json.loads(profile.read_text())
    store = (profile.parent / config["keystore"]).resolve()
    if not store.is_file():
        parser.error(f"Keystore does not exist: {store}")
    if os.name == "posix" and store.stat().st_mode & 0o077:
        parser.error("Keystore must be readable only by its owner (mode 600)")
    env = os.environ.copy()
    env.update({
        "PG_ANDROID_ABIS": args.abis,
        "PG_ANDROID_KEYSTORE": str(store),
        "PG_ANDROID_STORE_PASSWORD": config["store_password"],
        "PG_ANDROID_KEY_ALIAS": config["alias"],
        "PG_ANDROID_KEY_PASSWORD": config["key_password"],
    })
    root = Path(__file__).resolve().parent.parent
    # No secrets on the command line, no configuration-cache serialization,
    # and no long-lived Gradle daemon retaining the signing environment.
    flavour = args.flavour.capitalize()
    build_type = "release" if args.release else "device"
    tasks = [f":app:assemble{flavour}{build_type.capitalize()}", f":app:lint{flavour}{build_type.capitalize()}"]
    if args.check:
        tasks.extend([f":app:test{flavour}DebugUnitTest", f":app:lint{flavour}Debug"])
    if args.instrumentation:
        tasks.append(f":app:assemble{flavour}DeviceAndroidTest")
    subprocess.run([str(root / "android/gradlew"), "--no-daemon", "--no-configuration-cache",
                    "-Pkotlin.compiler.execution.strategy=in-process",
                    "-p", "android", *tasks],
                   cwd=root, env=env, check=True)
    apk = root / f"android/app/build/outputs/apk/{args.flavour}/{build_type}/app-{args.flavour}-{build_type}.apk"
    print(f"Signed {'release' if args.release else 'testing'} APK: {apk}")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        raise SystemExit(error.returncode) from None
