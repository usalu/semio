#!/bin/zsh
set -u
T=${0:A:h}
G="$T/🗑️generated"
tag=${1:-}
[[ "$tag" =~ '^[a-z0-9][a-z0-9-]{0,38}$' && -n ${PROCESS_ACCEPTANCE_SOURCE_TAG:-} ]] || exit 2
export SEMIO_LANGUAGE=en HUB_CPU=1 HUB_MEMORY=2560 HUB_ATTEMPTS=1
components=(process-extension-wood process-extension-concrete process-extension-metal)
for component in "${components[@]}"; do
 print -r -- "preflight $component"
 "$T/hub-build.sh" "$component" --preflight > "$G/$tag-$component-preflight.log" 2>&1 || exit 1
done
for component in "${components[@]}"; do
 print -r -- "building $component"
 "$T/hub-build.sh" "$component" > "$G/$tag-$component-build.log" 2>&1 || exit 1
done
for component in "${components[@]}"; do
 print -r -- "publishing $component"
 repo tools exec --light bun -- "$T/publish-hub.ts" "$component" > "$G/$tag-$component-publish.log" 2>&1 || exit 1
 repo tools exec --light bun -- "$T/publish-hub.ts" "$component" --verify --with-provenance > "$G/$tag-$component-identity.value" || exit 1
done
