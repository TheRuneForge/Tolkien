#!/bin/sh
# Installs toolchain packages from the Ubuntu APT repositories and puts them
# first on PATH.
#
#   sh .github/scripts/ubuntu-toolchain.sh nodejs npm python3
#
# The runner is ubuntu-latest, which follows the Ubuntu LTS. Ubuntu changes the
# packages of a release only through the maintenance and security updates it
# publishes for it (<release>-updates and <release>-security): fixes within the
# series for most packages, and for some, such as Rust, newer versions as well.
# Updating the package index and installing the unversioned packages (nodejs,
# python3, rustc, cargo) gives what Ubuntu has published for the release, which is
# what `apt update && apt upgrade` would give. When GitHub moves the label, the
# next release's series arrives on its own. Do not use packages whose names carry
# a version (python3.14, rustc-1.93) or pin a version.
#
# The runner image also has third-party APT sources (for example NodeSource).
# Only the Ubuntu archive is trusted here. After the install the script checks the
# sources APT prefers for each installed version (the highest priority apt-cache
# policy lists for it) and fails unless every one of them has Origin: Ubuntu in its
# Release file. At equal priority APT may take either, so a third-party source
# that ties with Ubuntu fails the check too.
set -eu
set -f

. /etc/os-release
if [ "${ID:-}" != ubuntu ]; then
  echo "This needs an Ubuntu runner, but the system is ${PRETTY_NAME:-unknown}." >&2
  exit 1
fi
if [ "$#" -eq 0 ]; then
  echo "usage: ubuntu-toolchain.sh <package> ..." >&2
  exit 2
fi

sudo=
[ "$(id -u)" -eq 0 ] || sudo=sudo
$sudo apt-get update
$sudo apt-get install --yes --no-install-recommends "$@"

# The sources whose Release file says Origin: Ubuntu, as "<uri> <suite>/<component>
# <arch> Packages". The URI is not enough to recognise them: the runner image
# reaches the Ubuntu archive through a mirror list (mirror+file:...).
ubuntu_sources=$(mktemp)
apt-cache policy | awk '
  /^ +[0-9]+ / { source = $0; sub(/^ +[0-9]+ /, "", source); next }
  /^ +release / { if ($0 ~ /[ ,]o=Ubuntu(,|$)/) print source }' >"$ubuntu_sources"

for package in "$@"; do
  installed=$(dpkg-query --showformat='${Version}' --show "$package")
  # apt-cache policy lists every source of the installed version below its line,
  # with its priority, in the order of the source files. The sources with the
  # highest priority are the ones APT takes the package from.
  if ! apt-cache policy "$package" | awk -v v="$installed" '
      FNR == NR { ubuntu[$0] = 1; next }
      $1 == "***" && $2 == v { listing = 1; count = 0; next }
      listing && /^ {8}[0-9]+ / {
        count++; priority[count] = $1 + 0; source = $0; sub(/^ +[0-9]+ /, "", source); name[count] = source; next }
      listing { listing = 0 }
      END {
        for (i = 1; i <= count; i++) if (priority[i] > top) top = priority[i]
        ok = count > 0
        for (i = 1; i <= count; i++) if (priority[i] == top && !(name[i] in ubuntu)) ok = 0
        exit !ok }' "$ubuntu_sources" -; then
    echo "$package $installed was not installed from the Ubuntu archive." >&2
    apt-cache policy "$package" >&2
    exit 1
  fi
done
rm -f "$ubuntu_sources"

# The runner image ships its own toolchains earlier on PATH; the packages
# installed here must win.
if [ -n "${GITHUB_PATH:-}" ]; then
  echo /usr/bin >>"$GITHUB_PATH"
fi
