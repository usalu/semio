#!/bin/sh
# The Rust tests of the tool server that read the build surface, on live with cache-disk-is-declared-stage. One hub step (slot 0); builds for tests only, installs nothing.
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_CHANGES=off SEMIO_LANGUAGE=en SEMIO_LAND_RUST_REMOTE=never SEMIO_LAND_REMOTE=never
cd /Users/ueli/Documents/semio || exit 2
timeout --signal=TERM 2520 nice -n 19 repo stage cargo "$HOME/.local/share/semio/cache-disk-is-declared-stage" --store=shared --configuration=prototype -- test --locked -p semio-framework-repo-mcp build_surface; a=$?
echo "build surface rust tests exit $a"; exit $a
