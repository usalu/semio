#!/bin/zsh
T=${0:A:h}
R=$(cd "$T/../../../../../../.." && pwd) || exit 1
G="$T/🗑️generated"
B="$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
robotic=process-extension-robotic
export SEMIO_LANGUAGE=en SEMIO_SCHEDULER_DIRECTORY="$G/browser-publish-scheduler"
cd "$R" || exit 1

publish_component() {
  repo capacity run --memory="$2" --cpu=1 -- "$B" "$T/publish-hub.ts" "$1"
}

wait_for_build() {
  local result_file="$G/d1201-$1-refresh.status"
  until [[ -s $result_file ]]; do sleep 8; done
  [[ $(cat "$result_file") == 0 ]]
}

wait_for_build robotic || exit 1
if ! "$B" "$T/publish-hub.ts" "$robotic" --verify > "$G/d1201-robotic-publication-verify.txt" 2>&1; then
  publish_component "$robotic" 1792 || exit $?
fi
wait_for_build process || exit 1
if ! "$B" "$T/publish-hub.ts" process --verify > "$G/d1201-process-publication-verify.txt" 2>&1; then
  publish_component process "${PROCESS_PUBLISH_MEMORY:-3072}" || exit $?
fi
"$B" "$T/activate-published-process.ts" || exit $?
print -r -- published > "$G/d1201-browser-publication.done"

if ! curl -sf -o /dev/null http://127.0.0.1:6022/; then
  nohup "$T/serve-6022.sh" > "$G/d1201-dev-serve-launch.txt" 2>&1 < /dev/null &
  preview=$!
  until curl -sf -o /dev/null http://127.0.0.1:6022/; do
    kill -0 "$preview" 2>/dev/null || exit 1
    sleep 5
  done
fi
V=${V:-d1201refresh} ACC_ONLY='hub browser' "$T/acceptance.sh"
