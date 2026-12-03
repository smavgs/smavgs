#!/bin/sh
set -eu
directory=$(CDPATH='' cd -- "$(dirname "$0")" && pwd)
if "$directory/smavgs" scan; then result=0; else result=$?; fi
if [ -t 0 ]; then
    printf '\nPress Return to close this check. '
    IFS= read -r reply || true
fi
exit "$result"
