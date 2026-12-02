#!/bin/zsh
# 🔁️ Run three utility probes and the world scenario against one verified publication pair.
cd "$(dirname "$0")" || exit 1
G=$PWD/🗑️generated
mkdir -p "$G"
V=${V:-wu-$(date +%Y%m%d%H%M%S)-$$}
PORT=${BIDI_PORT:-9579}
BUN=${WU_BUN:-/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun}
S="$G/$V-chain-status.txt"
: > "$S"
fail=0
verify() {
  "$BUN" "$PWD/publish-hub.ts" "$1" --verify --with-provenance 2>> "$G/$V-verify.txt"
}
valid_identity() {
  [[ "$1" =~ '^[0-9a-f]{64} [0-9a-f]{64}$' ]]
}
check_publications() {
  local process robotic
  process=$(verify process) && robotic=$(verify process-extension-robotic) &&
    [[ "$process" == "$served" && "$robotic" == "$robotic_served" ]] &&
    "$BUN" "$PWD/activate-published-process.ts" --verify >> "$G/$V-verify.txt" 2>&1
}
check_report() {
  python3 - "$1" "$served" "$robotic_served" <<'PY'
import json, sys
try:
    report = json.load(open(sys.argv[1], encoding="utf-8"))["run"]
    if report["passed"] is not True or report["ranSteps"] != report["expectedSteps"]:
        raise ValueError("scenario did not pass all steps")
    for key, expected in (("hubReceipt", sys.argv[2]), ("roboticReceipt", sys.argv[3])):
        receipt = report[key]
        if f"{receipt['wasmSha256']} {receipt['provenanceSha256']}" != expected:
            raise ValueError(f"{key} does not match the verified publication")
except (OSError, ValueError, KeyError, TypeError) as error:
    print(f"invalid report or publication identity: {error}", file=sys.stderr)
    sys.exit(1)
PY
}
served=$(verify process) && robotic_served=$(verify process-extension-robotic) && valid_identity "$served" && valid_identity "$robotic_served" || {
  echo 'initial publication verification failed' >> "$S"
  exit 1
}
echo "process=$served robotic=$robotic_served" >> "$S"
check_publications || { echo 'initial served activation verification failed' >> "$S"; exit 1; }
for n in 1 2 3; do
  tag="$V-$n"
  rm -f "$G/$tag-wu.status" "$G/$tag-wu-report.json"
  check_publications || { echo "$tag publication changed before run" >> "$S"; fail=1; break; }
  V="$tag" BIDI_PORT="$PORT" ./run-wu.sh
  rc=$?
  result=$(cat "$G/$tag-wu.status" 2>/dev/null || echo missing)
  echo "$tag status=$result exit=$rc" >> "$S"
  [[ "$result" == 0 && "$rc" == 0 ]] && check_report "$G/$tag-wu-report.json" && check_publications || { fail=1; break; }
done
if [[ "$fail" == 0 ]]; then
  rm -f "$G/$V-world.status" "$G/$V-world-report.json"
  check_publications || fail=1
  if [[ "$fail" == 0 ]]; then
    V="$V" PAIRS="world:$PORT" ./run-actions.sh
    rc=$?
    result=$(cat "$G/$V-world.status" 2>/dev/null || echo missing)
    echo "world status=$result exit=$rc" >> "$S"
    [[ "$result" == 0 && "$rc" == 0 ]] && check_report "$G/$V-world-report.json" && check_publications || fail=1
  fi
fi
echo "done fail=$fail" >> "$S"
exit "$fail"
