#!/bin/sh
# 🗃️ Sourced by the ticket's component and Hub builds (needs $ticket and $copy): compiled units go into a store of their own, which no older repo service cleans, and the cleanup runs with the ticket's program (🐍️build-cache-cleanup.sh). Takes effect only when the program is built and the copy hands both variables to its collector; otherwise the build runs as before.
cleanup="$ticket/🗑️generated/repo-cleanup/repo"
if [ -x "$cleanup" ] && grep -q '"SEMIO_CAS_ROOT","SEMIO_REPO_BINARY"' "$copy/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts"; then
  export SEMIO_CAS_ROOT="$HOME/.cache/semio/cas-components" SEMIO_REPO_BINARY="$cleanup"
  echo "unit store $SEMIO_CAS_ROOT, cleanup $SEMIO_REPO_BINARY"
else echo "unit store unchanged: cleanup program or collector change missing"; fi
