#!/bin/sh
# 🕳️ Usage: gap-cargo.sh <cargo arguments>. Takes the shared build slot and runs Cargo in a private overlay with placeholders for crates that have not reached this machine; nothing of the overlay is landed.
[ "$REWRITE_BUILD_SLOT" = held ] || { export REWRITE_BUILD_SLOT=held; exec sh "$(dirname "$0")/one-cargo.sh" sh "$0" "$@"; }
export SEMIO_LANGUAGE=en
here="$(cd "$(dirname "$0")" && pwd)"
cd "$here/../../../../../../.." || exit 1
stage="$HOME/Library/Caches/semio-rewrite-stage"
python3 "$here/../GIS-PLUGIN-PRODUCTION-READY/shared/gap-stage.py" "$PWD" "$stage" >&2 || exit 1
exec repo stage cargo "$stage" --store=shared --configuration=prototype -- "$@"
