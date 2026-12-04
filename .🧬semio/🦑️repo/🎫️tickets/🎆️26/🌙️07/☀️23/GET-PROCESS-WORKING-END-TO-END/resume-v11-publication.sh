#!/bin/zsh
# 🔁 Resumes the held v11 candidate from publication without rebuilding: publish, activate, record identities.
T=${0:A:h}
G="$T/🗑️generated"
export V=full-d1204-wasi-viewer-v11 PROCESS_ACCEPTANCE_SOURCE_TAG=full-d1204-wasi-viewer-v11 PROCESS_ACCEPTANCE_ISOLATED_TARGET=1 PROCESS_ACCEPTANCE_ALL_COMPONENTS=1 SEMIO_LANGUAGE=en
export SEMIO_SCHEDULER_DIRECTORY="${SEMIO_SCHEDULER_DIRECTORY:-$G/browser-publish-scheduler}"
B=${BUN_BINARY:-$(repo tools exec --light bun -- -p process.execPath)} || exit $?
cd "$T" || exit 1
[[ -s "$G/acceptance-source-$V.json" ]] || exit 1
rm -f -- "$G/$V.status" "$G/$V-"*"-identity.value" "$G/$V-publish-"*.txt "$G/$V-activate.txt"
phase=publish
trap 'rc=$?; printf "%s status=%s\n" "$phase" "$rc" > "$G/$V.status"' EXIT
components=(${(f)"$(repo tools exec --light python -- -B "$T/acceptance-five-components.py" list "$V")"})
(( ${#components} == 5 )) || exit 1
for component in $components; do
  phase="publish:$component"
  memory=2560; [[ $component == process-extension-robotic ]] && memory=1792
  repo capacity run --memory=$memory --cpu=1 -- "$B" "$T/publish-hub.ts" "$component" > "$G/$V-publish-$component.txt" 2>&1 || exit $?
done
phase=activate
"$B" "$T/activate-published-process.ts" > "$G/$V-activate.txt" 2>&1 || exit $?
phase=publication-identities
for component in $components; do
  identity=$("$B" "$T/publish-hub.ts" $component --verify --with-provenance 2> "$G/$V-$component-identity.txt") || exit $?
  [[ "$identity" =~ '^[0-9a-f]{64} [0-9a-f]{64}$' ]] || exit 1
  printf '%s\n' "$identity" > "$G/$V-$component-identity.value" || exit 1
done
cp "$G/$V-process-extension-robotic-identity.value" "$G/$V-robotic-identity.value" || exit 1
phase=published
