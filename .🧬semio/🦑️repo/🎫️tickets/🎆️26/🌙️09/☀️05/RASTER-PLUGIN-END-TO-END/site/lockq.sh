#!/bin/sh
# Runs one offline cargo query or lock update through the repository launcher with the crate cache of the earlier build, then restores the folder.
L=/Users/ueli/.l/f252/x/p-1d6af6d1/m/cargo/home
H=/private/tmp/p6/app/.cache/b/r/m/cargo/home
cd /private/tmp/p6/app || exit 1
mv "$H/registry" "$H/registry.own" && ln -s "$L/registry" "$H/registry" || exit 1
trap 'rm -f "$H/registry"; mv "$H/registry.own" "$H/registry"' EXIT
env SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off repo cargo --store=shared --configuration=release -- "$@"
