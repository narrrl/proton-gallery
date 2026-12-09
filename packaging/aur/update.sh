#!/usr/bin/env bash
# Point the AUR packages at a new upstream release: rewrite pkgver, reset
# pkgrel, refresh the checksums that depend on the version, and regenerate
# every .SRCINFO.
#
# Usage: ./update.sh 0.5.0
set -euo pipefail

version="${1:-}"
if [[ -z $version ]]; then
  echo "usage: ${0##*/} <version>" >&2
  exit 2
fi

cd "$(dirname "$(readlink -f "$0")")"

# The -git package derives its pkgver from git describe, so only the
# release-based packages are versioned here.
for pkg in proton-gallery proton-gallery-bin axion-gallery-bin; do
  sed -i -e "s/^pkgver=.*/pkgver=$version/" -e "s/^pkgrel=.*/pkgrel=1/" "$pkg/PKGBUILD"
  (cd "$pkg" && updpkgsums && rm -f -- *.tar.gz *.deb *.pmtiles)
done

# --printsrcinfo does not run pkgver(), so let makepkg clone the source and
# write the current git describe version back into the -git PKGBUILD first.
# --noprepare skips the cargo fetch in prepare().
(cd proton-gallery-git && makepkg -od --noprepare --noconfirm && rm -rf src proton-gallery-git basemap-v1.pmtiles)

for pkg in proton-gallery proton-gallery-git proton-gallery-bin axion-gallery-bin; do
  (cd "$pkg" && makepkg --printsrcinfo > .SRCINFO)
  echo "updated $pkg"
done
