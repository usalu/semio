#!/bin/zsh
# 🧩️ Builds the current catalogue changes with the retained stage graph and normal managed capacity.
setopt errexit pipefail
ticket=${0:A:h}
cd "${ticket%%/.🧬semio/*}"
export SEMIO_LANGUAGE=en STAGE=/Users/ueli/.lp/stage
export JOBS=1 GRANT_MB=${GRANT_MB:-2560}
export STAGE_LANE=1
repo tools exec --light bun -- "$ticket/stage-example-inputs.ts" "$STAGE" "$ticket/🗑️generated/stage-example-inputs.json"
exec /bin/zsh "$ticket/stage-wasm.sh" examples-resumed
