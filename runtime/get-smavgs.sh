#!/bin/sh
# Install the version named by this script, then scan the chosen folder.
set -eu
version=0.3.0
case $(uname -s) in
  Darwin) system=apple-darwin ;;
  Linux) system=unknown-linux-gnu ;;
  *) echo 'Choose a macOS or GNU/Linux release.' >&2; exit 1 ;;
esac
case $(uname -m) in
  x86_64|amd64) cpu=x86_64 ;;
  arm64|aarch64) cpu=aarch64 ;;
  *) echo 'This release supports x86-64 and ARM64.' >&2; exit 1 ;;
esac
name="smavgs-$version-$cpu-$system"
base="${XDG_DATA_HOME:-$HOME/.local/share}/smavgs"
mkdir -p "$base"
base=$(CDPATH= cd -- "$base" && pwd)
kit="$base/$name"
if [ ! -x "$kit/smavgs" ]; then
    stage=$(mktemp -d "$base/.install.XXXXXXXX")
    trap 'rm -rf "$stage"' EXIT
    url="https://github.com/smavgs/smavgs/releases/download/v$version/$name.tar.gz"
    curl --fail --silent --show-error --location --retry 2 "$url" -o "$stage/$name.tar.gz"
    curl --fail --silent --show-error --location --retry 2 "$url.sha256" -o "$stage/$name.tar.gz.sha256"
    (
        cd "$stage"
        if command -v sha256sum >/dev/null; then sha256sum -c "$name.tar.gz.sha256" >&2
        else shasum -a 256 -c "$name.tar.gz.sha256" >&2; fi
        tar -xzf "$name.tar.gz"
        test -x "$name/smavgs" && test -x "$name/smavg" && test -x "$name/smavg-mcp"
    )
    # Both installers can finish safely when two agents request the same release.
    (
        cd "$base"
        "$stage/$name/libexec/python/bin/python3" -I -B -c '
import errno, os, sys
try:
    os.rename(sys.argv[1], sys.argv[2])
except OSError as error:
    if error.errno not in (errno.EEXIST, errno.ENOTEMPTY) or not os.access(os.path.join(sys.argv[2], "smavgs"), os.X_OK):
        raise
' "$stage/$name" "$name"
    )
    rm -rf "$stage"
    trap - EXIT
fi
printf 'Installed kit: %s\n' "$kit" >&2
exec "$kit/smavgs" scan "$@"
