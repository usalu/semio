#!/bin/sh
# 🧩️ Describes and publishes the Trinity component for the browser, then regenerates the catalog. Run through ../one-cargo.sh once Trinity sources compile.
cd "$(dirname "$0")/../../../../../../../.." || exit 1
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}" SEMIO_BUILD_MODE=prototype
echo "start $(date '+%F %T')"
repo ./📜️script.ts components describe trinity --profile prototype --facet browser --snapshot-sources &&
  repo "./✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts" generate
code=$?
echo "end $(date '+%F %T') exit $code"
exit "$code"
