#!/bin/sh
# 🔄️ Starts the existing staged CAD host and runs isolated browser checks in one capacity grant.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$here/../../../../../../.."
if [ "${1:-}" != --granted ]; then
  exec repo capacity run --lang=en --memory=3072 --cpu=2 -- sh "$here/browser-followup.sh" --granted "$@"
fi
shift
digest=$1
shift
suffix=targeted
if [ "$#" -eq 0 ]; then
  suffix=restart
  set -- viewer editing io-cancel io-unknown io-oversize io-dwg
elif [ "$#" -eq 1 ]; then
  suffix=$1
fi
receipt=".cache/b/p/m/browser/prototype/modules/📐️cad/🧾️receipt.json"
jq -e --arg digest "$digest" '.wasmSha256 == $digest' "$receipt" >/dev/null
generated="$here/🗑️generated"
out=${CAD_FOLLOWUP_OUTPUT:-"$generated/followup-${digest%"${digest#????????}"}-$suffix"}
mkdir -p "$out"
: > "$out/summary.txt"
bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
if ! curl -fsS -m 5 -o /dev/null http://127.0.0.1:6020/ 2>/dev/null; then
  : > "$out/serve.log"
  S_OS_PORT=6020 "$bun" "$here/serve-cad-native.ts" > "$out/serve.log" 2>&1 &
  server=$!
  trap 'kill "$server" 2>/dev/null || true' EXIT
  trap 'exit 130' INT
  trap 'exit 143' TERM
  attempts=0
  until rg -Fq 'Cad dev host ready on http://127.0.0.1:6020/' "$out/serve.log"; do
    kill -0 "$server" 2>/dev/null && [ "$attempts" -lt 80 ] || exit 1
    sleep 3
    attempts=$((attempts + 1))
  done
fi
curl -fsS -m 10 -o /dev/null -w "6020 %{http_code}\n" http://127.0.0.1:6020/
if [ "${CAD_FOLLOWUP_VERIFY_SERVED:-0}" = 1 ]; then
  "$bun" "$here/verify-served-cad.ts" http://127.0.0.1:6020/ "$digest" "$generated/native-stage/📐️cad/transpiled" > "$out/served-component.txt" 2>&1
fi

failures=0
run() {
  label=$1; script=$2; report=$3; shift 3
  rm -f "$generated/journey/$report.json"
  result=0
  JOURNEY="$label-followup" timeout 500 "$bun" "$here/$script.ts" "$@" > "$out/$label.log" 2>&1 || result=$?
  if [ -f "$generated/journey/$report.json" ]; then
    cp "$generated/journey/$report.json" "$out/$label.json"
  elif [ "$result" -eq 0 ]; then
    result=1
  fi
  echo "$label exit $result" >> "$out/summary.txt"
  if [ "$result" -ne 0 ]; then failures=$((failures + 1)); fi
}

for check do
  case "$check" in
    hydration-probe) run hydration-probe probe-member-hydration probe-member-hydration en ;;
    boot-probe) run boot-probe probe-boot probe-boot en ;;
    viewer) run viewer cad-journey-viewer cad-journey-viewer en ;;
    viewer-capture) CAD_CAPTURE_ROLE_ARCHIVE=1 run viewer-capture cad-journey-viewer cad-journey-viewer en ;;
    viewer-unedited) run viewer-unedited viewer-unedited viewer-unedited en de ;;
    editing) run editing cad-journey-editing cad-journey-editing en de ;;
    context) run context cad-journey-context cad-journey-context en de ;;
    child-history) run child-history cad-child-history-probe cad-child-history-probe en ;;
    example-command) run example-command cad-example-command-probe cad-example-command-probe en ;;
    io-positive|io-obj|io-step|io-cancel|io-unknown|io-oversize|io-dwg)
      export CAD_IO_SCENARIO=${check#io-}
      run "$check" cad-journey-io "cad-journey-$check" en de ;;
    *) exit 2 ;;
  esac
done
echo done >> "$out/summary.txt"
test "$failures" -eq 0
