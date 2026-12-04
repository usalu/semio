#!/bin/zsh
# 🏗️ Rebuilds and verifies Process and robotic against the held source receipt before running Firefox.
T=${0:A:h}
G="$T/🗑️generated"
B=${BUN_BINARY:-$(SEMIO_LANGUAGE=en repo tools exec --light bun -- -p process.execPath)} || exit $?
V=${V:-process-rebuild-$(date +%Y%m%d%H%M%S)-$$}
export SEMIO_LANGUAGE=en SEMIO_SCHEDULER_DIRECTORY="${SEMIO_SCHEDULER_DIRECTORY:-$G/browser-publish-scheduler}"
cd "$T" || exit 1
hub_preflight() {
  ./hub-build.sh "$1" --preflight-inherited > "$G/$V-preflight-$1.txt" 2>&1
}
run_preflight_batch() {
  local component
  for component in "$@"; do
    hub_preflight "$component" || return $?
  done
}
if [[ ${1:-} == --preflight-group ]]; then
  shift
  (( $# > 0 )) || exit 2
  run_preflight_batch "$@"
  exit $?
fi
if [[ ${1:-} == --extension-group ]]; then
  shift
  [[ ${PROCESS_ACCEPTANCE_ALL_COMPONENTS:-0} == 1 && ${PROCESS_ACCEPTANCE_ISOLATED_TARGET:-0} == 1 &&
     -n ${PROCESS_ACCEPTANCE_SOURCE_TAG:-} && "$PROCESS_ACCEPTANCE_SOURCE_TAG" == "$V" &&
     -s "$G/acceptance-source-$V.json" ]] || exit 2
  expected=(process-extension-robotic process-extension-wood process-extension-concrete process-extension-metal)
  [[ "${(j: :)@}" == "${(j: :)expected}" ]] || exit 2
  for component in "$@"; do
    print -r -- "$component" > "$G/$V-extension-phase.$$.tmp" || exit 1
    mv -f -- "$G/$V-extension-phase.$$.tmp" "$G/$V-extension.phase" || exit 1
    SEMIO_BUILD_PARALLEL=1 HUB_CPU=1 HUB_MEMORY=2560 ./hub-build.sh "$component" --build-inherited > "$G/$V-build-$component.txt" 2>&1 || exit $?
  done
  exit 0
fi
if [[ -e "$G/$V.status" || -e "$G/$V-extension.phase" || -e "$G/$V-build-process.txt" || -e "$G/$V-process-identity.value" || -e "$G/$V-robotic-identity.value" ]] ||
  ! (setopt NO_CLOBBER; print -r -- $$ > "$G/$V.claim") 2>/dev/null; then
  print -ru2 -- "Process browser acceptance requires a fresh run tag: $V"
  exit 1
fi
phase=source
trap 'rc=$?; if [[ "$phase" == build:extensions && -f "$G/$V-extension.phase" ]]; then current=$(<"$G/$V-extension.phase"); case "$current" in process-extension-(robotic|wood|concrete|metal)) phase="build:$current" ;; esac; fi; printf "%s status=%s\n" "$phase" "$rc" > "$G/$V.status"' EXIT
trap 'exit 143' TERM
trap 'exit 130' INT
source_tag=${PROCESS_ACCEPTANCE_SOURCE_TAG:-}
if [[ -n "$source_tag" && ! "$source_tag" =~ '^[a-z0-9][a-z0-9-]{0,40}$' ]]; then exit 2; fi
[[ -s "$G/acceptance-source${source_tag:+-$source_tag}.json" ]] || exit 1
components=(process process-extension-robotic)
if [[ ${PROCESS_ACCEPTANCE_ALL_COMPONENTS:-0} == 1 ]]; then
  [[ -n "$source_tag" && "$source_tag" == "$V" && ${PROCESS_ACCEPTANCE_ISOLATED_TARGET:-0} == 1 ]] || exit 2
  component_list=$(repo tools exec --light python -- -B "$T/acceptance-five-components.py" list "$source_tag") || exit $?
  components=("${(@f)component_list}")
fi
phase=lock-preflight
V="$V" BUN_BINARY="$B" repo capacity run --memory=1024 --cpu=1 -- zsh "$T/rebuild-process-acceptance.sh" --preflight-group "${components[@]}" || exit $?
build_one() {
  local component=$1 memory=${HUB_MEMORY:-2560}
  phase="build:$component"
  [[ "$component" == process-extension-robotic ]] && memory=${ROBOTIC_HUB_MEMORY:-$memory}
  [[ "$component" == process-extension-(wood|concrete|metal) ]] && memory=${MATERIAL_HUB_MEMORY:-2560}
  HUB_CPU=${HUB_CPU:-1} HUB_MEMORY=$memory HUB_ATTEMPTS=${HUB_ATTEMPTS:-1} ./hub-build.sh "$component" > "$G/$V-build-$component.txt" 2>&1
}
extensions=(process-extension-robotic process-extension-wood process-extension-concrete process-extension-metal)
robotic_memory=${ROBOTIC_HUB_MEMORY:-${HUB_MEMORY:-2560}}
material_memory=${MATERIAL_HUB_MEMORY:-2560}
if [[ ${PROCESS_ACCEPTANCE_ALL_COMPONENTS:-0} == 1 && "${(j: :)components}" == "process ${(j: :)extensions}" &&
      ${HUB_CPU:-1} == 1 && "$robotic_memory" =~ '^[1-9][0-9]*$' && "$material_memory" =~ '^[1-9][0-9]*$' ]] &&
      (( robotic_memory <= 2560 && material_memory <= 2560 )); then
  build_one process || exit $?
  phase=build:extensions
  V="$V" BUN_BINARY="$B" HUB_ATTEMPTS=${HUB_ATTEMPTS:-1} repo capacity run --memory=2560 --cpu=1 -- zsh "$T/rebuild-process-acceptance.sh" --extension-group "${extensions[@]}" || exit $?
else
  for component in "${components[@]}"; do build_one "$component" || exit $?; done
fi
if [[ ${PROCESS_ACCEPTANCE_ALL_COMPONENTS:-0} == 1 ]]; then
  phase=dependency-proof
  repo tools exec --light python -- -B "$T/acceptance-five-components.py" proof "$source_tag" > "$G/$V-dependency-proof.txt" 2>&1 || exit $?
fi
if [[ -n ${PUBLICATION_AFTER_CONTROLLER:-} ]]; then
  phase=wait-prior-controller
  publication_wait=${PUBLICATION_WAIT_SECONDS:-1800}
  [[ "$publication_wait" =~ '^[1-9][0-9]*$' ]] || exit 2
  deadline=$((SECONDS + publication_wait))
  while true; do
    prior_status=
    [[ -s "$PUBLICATION_AFTER_CONTROLLER" ]] && prior_status=$(<"$PUBLICATION_AFTER_CONTROLLER")
    [[ "$prior_status" =~ '^[a-zA-Z0-9_-]+ status=[0-9]+$' ]] && break
    (( SECONDS < deadline )) || exit 1
    sleep 5
  done
fi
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
publish_components=(process-extension-robotic process)
[[ ${PROCESS_ACCEPTANCE_ALL_COMPONENTS:-0} == 1 ]] && publish_components=("${components[@]}")
for component in "${publish_components[@]}"; do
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
if [[ ${PROCESS_ACCEPTANCE_ALL_COMPONENTS:-0} == 1 ]]; then
  for component in "${components[@]}"; do
    identity=$("$B" "$T/publish-hub.ts" "$component" --verify --with-provenance 2> "$G/$V-$component-identity.txt") || exit $?
    [[ "$identity" =~ '^[0-9a-f]{64} [0-9a-f]{64}$' ]] || exit 1
    printf '%s\n' "$identity" > "$G/$V-$component-identity.value" || exit 1
  done
fi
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
