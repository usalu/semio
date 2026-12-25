#!/bin/sh
# Runs the repo binary from a frozen checkout without a fleet registration, so that its mesh check does not block on the fleet drive while that does not respond. For SEMIO_REPO_BINARY; only for commands with absolute paths, others keep their folder.
case "$1" in cache) cd "${REPO_FOLDER:-/Users/ueli/.l/3f08/c/d86e745d9b92}" ;; esac
exec "/Users/ueli/.local/share/semio/repo/g/eeda30d1b5adf442401751546e458f0057829b5745e6e43f074a7030cdec1fce/repo" "$@"
