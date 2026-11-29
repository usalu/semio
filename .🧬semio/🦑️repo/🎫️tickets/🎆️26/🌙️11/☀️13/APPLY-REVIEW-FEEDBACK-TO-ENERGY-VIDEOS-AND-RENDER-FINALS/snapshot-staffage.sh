#!/usr/bin/env bash
# Usage: snapshot-staffage.sh <target-workspace-dir>   freezes the staffage sources (exporter, schema, catalog) into <target>/🎓️teaching/🏛️architecture/🧍️staffage with the framework linked beside it, so relative imports keep resolving;
# render with SEMIO_STAFFAGE_SOURCES=<target>/🎓️teaching/🏛️architecture/🧍️staffage while other lanes keep editing the live staffage tree. Delete the target when the renders are done.
set -eu
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"; TARGET="$1"
mkdir -p "$TARGET/🎓️teaching/🏛️architecture"
[ -e "$TARGET/🧰️framework" ] || ln -s "$ROOT/🧰️framework" "$TARGET/🧰️framework"
rm -rf "$TARGET/🎓️teaching/🏛️architecture/🧍️staffage"
cp -R "$ROOT/🎓️teaching/🏛️architecture/🧍️staffage" "$TARGET/🎓️teaching/🏛️architecture/🧍️staffage"
find "$TARGET/🎓️teaching/🏛️architecture/🧍️staffage" -name .DS_Store -delete
echo "$TARGET/🎓️teaching/🏛️architecture/🧍️staffage"
