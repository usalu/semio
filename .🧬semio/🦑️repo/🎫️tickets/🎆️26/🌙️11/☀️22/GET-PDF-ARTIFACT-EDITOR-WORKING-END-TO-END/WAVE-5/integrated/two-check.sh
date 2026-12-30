#!/bin/sh
# 🧪️ Round two's compile turn, run once wave 4 has landed: one gate turn of metadata checks on a fresh copy of the live tree (~/.l/3f08/w4), round two step by step (wave5-stepN.patch, logs w5-check, w5b-check, w5c-check), each only if the one before passed; the raw media route (w5d-check) only if its shared Rust is in the live tree. Start it detached with: python3 start-turn.py
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; T="$(CDPATH= cd -- "$here/../.." && pwd)"; child=""
out="$T/🗑️generated/cargo"; lock="$out/lock"; queue="$out/queue"
mkdir -p "$queue"; turn="${CARGO_GATE_PRIORITY:-8}-$(date +%s)-$$"; echo w5-check > "$queue/$turn"
echo "$(date) queued as $turn"
trap 'rm -f "$queue/$turn"' EXIT; trap 'echo "$(date) signal, stopping"; exit 143' INT TERM
while :; do
  for waiting in "$queue"/*; do kill -0 "${waiting##*-}" 2>/dev/null || rm -f "$waiting"; done
  holder="$(cat "$lock/pid" 2>/dev/null || true)"; if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then rm -rf "$lock"; fi
  first="$(ls "$queue" | sort | head -1)"; if [ "$first" = "$turn" ] && mkdir "$lock" 2>/dev/null; then break; fi
  sleep 2
done
tree() { for each in $(pgrep -P "$1"); do tree "$each"; done; kill "$1" 2>/dev/null; }
echo $$ > "$lock/pid"; echo w5-check > "$lock/name"; rm -f "$queue/$turn"; trap '[ -n "$child" ] && tree "$child"; rm -rf "$lock"; echo "$(date) turn ended"' EXIT
echo "$(date) holds the gate"
cd "$T/../../../../../../.." || exit 1
export LC_ALL=en_US.UTF-8 SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_BUILD_BUDGET_MS=0 CARGO_BUILD_JOBS=3
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}"
free() { df -g "$HOME" | awk 'NR==2 {print $4}'; }
[ "$(free)" -ge 10 ] || { echo "only $(free) GB free, the turn needs 10 GB free (the rest belongs to the engine build)"; exit 9; }
python3 "$here/stack-wave5.py" > "$out/w5-stack.log" 2>&1 || { tail -20 "$out/w5-stack.log"; echo "round two does not stack, LOG $out/w5-stack.log"; exit 3; }
grep -q '^base: live tree with wave 4 landed' "$out/w5-stack.log" || { echo "wave 4 is not in the live tree"; exit 3; }
python3 "$T/WAVE-4/integrated/copy-wave4.py" live || exit 3
copy="$HOME/.l/3f08/w4"; manifest="$copy/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml"
packages="semio-s-artifact-stdio-pdf semio-s-artifact-stdio-pdf-page-editor-tests semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests semio-s-artifact-stdio-pdf-native-save-original-tests"
store="$SEMIO_MACHINE_STATE_DIRECTORY/b/r/m"; lane="$store/u/l/p0df17"
if [ ! -d "$lane" ]; then
  for source in "$store/note-lane-keep" "$store/u/l/p1a359" ""; do [ -z "$source" ] || [ -d "$source" ] && break; done
  if [ -n "$source" ]; then cp -cRp "$source" "$lane" || exit 1; echo "own lane p0df17 cloned from $source"; else mkdir -p "$lane"; echo '{"version":1}' > "$lane/lane.json"; echo "own lane p0df17 started empty"; fi
fi
claim() {
  python3 - "$lane/lane.json" $packages <<'PY' || exit 1
import glob, hashlib, json, os, sys, time
path, crates = sys.argv[1], sorted(set(sys.argv[2:]))
for ledger in glob.glob(os.path.join(os.path.dirname(path), "t-*", "lane.ledger")):
    row = json.load(open(ledger))
    row = {"version": 1, "targetDirectory": os.path.realpath(os.path.dirname(ledger)), "sharedBuild": row["sharedBuild"]}
    open(ledger, "w", encoding="utf8").write(json.dumps(row, separators=(",", ":"), ensure_ascii=False) + "\n")
record = json.load(open(path))
record.update(version=1, id="p0df17", createdMs=record.get("createdMs", int(time.time() * 1000)), usedMs=int(time.time() * 1000), flavour="prototype", workspace=record.get("workspace", "3f08bbea4d32"), crateKey=hashlib.sha256(json.dumps(crates, separators=(",", ":")).encode()).hexdigest()[:12], crates=crates)
record.pop("session", None); record.pop("agent", None)
json.dump(record, open(path, "w"), separators=(",", ":"))
PY
}
check() {
  name="$1"; log="$out/$name.log"; echo "$name" > "$lock/name"; claim
  set -- --all-targets --keep-going; for package in $packages; do set -- -p "$package" "$@"; done
  repo capacity run --memory=3072 --cpu=3 --jobs=3 -- repo cargo --store=shared --configuration=prototype --parallelism=3 -- check --manifest-path "$manifest" "$@" > "$log" 2>&1 & child=$!
  while kill -0 "$child" 2>/dev/null; do
    case "$(grep -a -m1 'building in lane' "$log")" in ""|*"building in lane p0df17 "*) ;; *) tree "$child"; echo "STOPPED $name: the tool chose another lane, LOG $log"; return 9 ;; esac
    [ "$(free)" -ge 10 ] || { tree "$child"; echo "STOPPED $name: less than 10 GB free, LOG $log"; return 9; }
    sleep 4
  done
  wait "$child"; code=$?; child=""
  grep -aE '^error|^First failure|could not compile|^ *--> .*error' "$log" | awk '!seen[$0]++' | head -30 | cut -c1-300
  echo "$(date) $name EXIT $code LOG $log"; return "$code"
}
step() {
  patch -p1 -F0 --batch --forward --no-backup-if-mismatch -d "$copy" < "$here/$2" > "$out/$1-apply.log" 2>&1 || { echo "$2 does not apply to the copy, LOG $out/$1-apply.log"; return 5; }
  check "$1"
}
for pair in w5-check:wave5-step1.patch w5b-check:wave5-step2.patch w5c-check:wave5-step3.patch; do
  step "${pair%%:*}" "${pair#*:}" || { echo "stopped after ${pair%%:*}; the earlier results stand"; exit 6; }
done
if patch -p1 -F0 --batch --forward -R --dry-run -d . < "$T/WAVE-4/large-edits/raw-route-shared.patch" >/dev/null 2>&1; then step w5d-check wave5-raw.patch || exit 7
else echo "w5d-check skipped: raw-route-shared is not in the live tree"; fi
