#!/bin/zsh
# 🏗️ Rebuilds and verifies Process and robotic against the held source receipt before running Firefox.
T=${0:A:h}
G="$T/🗑️generated"
B=${BUN_BINARY:-$(SEMIO_LANGUAGE=en repo tools exec --light bun -- -p process.execPath)} || exit $?
V=${V:-process-rebuild-$(date +%Y%m%d%H%M%S)-$$}
export SEMIO_LANGUAGE=en SEMIO_SCHEDULER_DIRECTORY="${SEMIO_SCHEDULER_DIRECTORY:-$G/browser-publish-scheduler}"
cd "$T" || exit 1
if [[ -e "$G/$V.status" || -e "$G/$V-build-process.txt" || -e "$G/$V-process-identity.value" || -e "$G/$V-robotic-identity.value" ]] ||
  ! (setopt NO_CLOBBER; print -r -- $$ > "$G/$V.claim") 2>/dev/null; then
  print -ru2 -- "Process browser acceptance requires a fresh run tag: $V"
  exit 1
fi
phase=source
trap 'rc=$?; printf "%s status=%s\n" "$phase" "$rc" > "$G/$V.status"' EXIT
source_tag=${PROCESS_ACCEPTANCE_SOURCE_TAG:-}
if [[ -n "$source_tag" && ! "$source_tag" =~ '^[a-z0-9][a-z0-9-]{0,40}$' ]]; then exit 2; fi
[[ -s "$G/acceptance-source${source_tag:+-$source_tag}.json" ]] || exit 1
for component in process process-extension-robotic; do
  phase="lock-preflight:$component"
  ./hub-build.sh "$component" --preflight > "$G/$V-preflight-$component.txt" 2>&1 || exit $?
done
for component in process process-extension-robotic; do
  phase="build:$component"
  memory=${HUB_MEMORY:-2560}
  [[ "$component" == process-extension-robotic ]] && memory=${ROBOTIC_HUB_MEMORY:-$memory}
  HUB_CPU=${HUB_CPU:-1} HUB_MEMORY=$memory HUB_ATTEMPTS=${HUB_ATTEMPTS:-1} ./hub-build.sh "$component" > "$G/$V-build-$component.txt" 2>&1 || exit $?
done
if [[ -n "$PUBLISH_AFTER_PREVIEW_STOP" ]]; then
  phase=wait-preview-stop
  publication_wait=${PUBLICATION_WAIT_SECONDS:-1800}
  [[ "$publication_wait" =~ '^[1-9][0-9]*$' ]] || exit 2
  deadline=$((SECONDS + publication_wait))
  until [[ -s "$PUBLISH_AFTER_PREVIEW_STOP" ]]; do
    (( SECONDS < deadline )) || exit 1
    sleep 5
  done
  [[ $(<"$PUBLISH_AFTER_PREVIEW_STOP") == 'preview stopped' ]] || exit 1
fi
for component in process-extension-robotic process; do
  phase="publish:$component"
  memory=2560
  [[ "$component" == process-extension-robotic ]] && memory=1792
  repo capacity run --memory="$memory" --cpu=1 -- "$B" "$T/publish-hub.ts" "$component" > "$G/$V-publish-$component.txt" 2>&1 || exit $?
done
phase=activate
"$B" "$T/activate-published-process.ts" > "$G/$V-activate.txt" 2>&1 || exit $?
if [[ ${PUBLISH_ONLY:-0} != 1 && -n "$BROWSER_AFTER_NATIVE" ]]; then
  phase=wait-native
  until [[ -s "$BROWSER_AFTER_NATIVE" ]]; do sleep 5; done
fi
phase=publication-identities
process_identity=$("$B" "$T/publish-hub.ts" process --verify --with-provenance 2> "$G/$V-process-identity.txt") || exit $?
robotic_identity=$("$B" "$T/publish-hub.ts" process-extension-robotic --verify --with-provenance 2> "$G/$V-robotic-identity.txt") || exit $?
[[ "$process_identity" =~ '^[0-9a-f]{64} [0-9a-f]{64}$' && "$robotic_identity" =~ '^[0-9a-f]{64} [0-9a-f]{64}$' ]] || exit 1
printf '%s\n' "$process_identity" > "$G/$V-process-identity.value" || exit 1
printf '%s\n' "$robotic_identity" > "$G/$V-robotic-identity.value" || exit 1
if [[ ${PUBLISH_ONLY:-0} == 1 ]]; then
  phase=published
  exit 0
fi
phase=browser
V="$V-published-run" BUN_BINARY="$B" EXPECTED_PROCESS_IDENTITY="$process_identity" EXPECTED_ROBOTIC_IDENTITY="$robotic_identity" ./run-published-process-acceptance.sh || exit $?
phase=browser-complete
