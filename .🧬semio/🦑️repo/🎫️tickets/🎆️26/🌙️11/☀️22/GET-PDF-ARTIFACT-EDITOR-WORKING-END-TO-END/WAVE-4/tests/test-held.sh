#!/bin/sh
# 🧪️ Runs cargo on PDF workspace crates, holding the cargo gate, in a lane of its own (p0df17): sh test-held.sh <log name> <crate[,crate…]> [arguments…]
# Tests the live tree; CARGO_VERB=check with PDF_MANIFEST=<copy manifest> checks a copy instead (all targets of the named crates).
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; T="$(CDPATH= cd -- "$here/../.." && pwd)"; child=""; name="$1"; packages="$2"; shift 2; verb="${CARGO_VERB:-test}"
out="$T/🗑️generated/cargo"; lock="$out/lock"; queue="$out/queue"; log="$out/$name.log"
mkdir -p "$queue"; turn="${CARGO_GATE_PRIORITY:-2}-$(date +%s)-$$"; echo "$name" > "$queue/$turn"
trap 'rm -f "$queue/$turn"' EXIT; trap 'exit 143' INT TERM
while :; do
  for waiting in "$queue"/*; do kill -0 "${waiting##*-}" 2>/dev/null || rm -f "$waiting"; done
  holder="$(cat "$lock/pid" 2>/dev/null || true)"; if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then rm -rf "$lock"; fi
  first="$(ls "$queue" | sort | head -1)"; if [ "$first" = "$turn" ] && mkdir "$lock" 2>/dev/null; then break; fi
  sleep 2
done
tree() { for each in $(pgrep -P "$1"); do tree "$each"; done; kill "$1" 2>/dev/null; }
echo $$ > "$lock/pid"; echo "$name" > "$lock/name"; rm -f "$queue/$turn"; trap '[ -n "$child" ] && tree "$child"; rm -rf "$lock"' EXIT
cd "$T/../../../../../../.." || exit 1
export LC_ALL=en_US.UTF-8 SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_BUILD_BUDGET_MS=0 CARGO_BUILD_JOBS=3
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}"
export SEMIO_PDF_CORPUS="${SEMIO_PDF_CORPUS:-$T/🗑️generated/fixtures/corpus}" SEMIO_REDACTION_OUTPUT="$T/🗑️generated/redaction" SEMIO_PDF_PHOTO_OUTPUT="$T/🗑️generated/photo-out"
mkdir -p "$SEMIO_REDACTION_OUTPUT" "$SEMIO_PDF_PHOTO_OUTPUT"
free() { df -g "$HOME" | awk 'NR==2 {print $4}'; }
[ "$(free)" -ge 9 ] || { echo "only $(free) GB free, 8 GB stay free"; exit 9; }
store="$SEMIO_MACHINE_STATE_DIRECTORY/b/r/m"; lane="$store/u/l/p0df17"
if [ ! -d "$lane" ]; then cp -cRp "$store/u/l/p31428" "$lane" || exit 1; fi
python3 - "$lane/lane.json" "$packages" <<'PY' || exit 1
import glob, hashlib, json, os, sys, time
path, crates = sys.argv[1], sorted(set(sys.argv[2].split(",")))
for ledger in glob.glob(os.path.join(os.path.dirname(path), "t-*", "lane.ledger")):
    row = json.load(open(ledger))
    row = {"version": 1, "targetDirectory": os.path.realpath(os.path.dirname(ledger)), "sharedBuild": row["sharedBuild"]}
    open(ledger, "w", encoding="utf8").write(json.dumps(row, separators=(",", ":"), ensure_ascii=False) + "\n")
record = json.load(open(path))
record.update(id="p0df17", usedMs=int(time.time() * 1000), flavour="prototype", crateKey=hashlib.sha256(json.dumps(crates, separators=(",", ":")).encode()).hexdigest()[:12], crates=crates)
record.pop("session", None); record.pop("agent", None)
json.dump(record, open(path, "w"), separators=(",", ":"))
PY
if [ "$verb" = test ]; then set -- --lib --no-fail-fast "$@"; else set -- --all-targets --keep-going "$@"; fi
for package in $(echo "$packages" | tr ',' ' '); do set -- -p "$package" "$@"; done
repo capacity run --memory=3072 --cpu=3 --jobs=3 -- repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$verb" --manifest-path "${PDF_MANIFEST:-✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml}" "$@" > "$log" 2>&1 & child=$!
while kill -0 "$child" 2>/dev/null; do
  case "$(grep -a -m1 'building in lane' "$log")" in ""|*"building in lane p0df17 (warm)"*) ;; *) tree "$child"; echo "STOPPED: the tool chose another lane, LOG $log"; exit 9 ;; esac
  [ "$(free)" -ge 8 ] || { tree "$child"; echo "STOPPED: less than 8 GB free, LOG $log"; exit 9; }
  sleep 4
done
wait "$child"; code=$?; child=""
grep -aE '^error|^First failure|^test result|[.][.][.] FAILED|panicked at|could not compile|^failures:' "$log" | awk '!seen[$0]++' | head -60 | cut -c1-300
echo "EXIT $code LOG $log"; exit $code
