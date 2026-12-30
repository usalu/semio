#!/bin/sh
# 🧱️ Links one component of the hub workspace from the live tree by the note session's cargo route. It takes no lock itself, run it under the gate:
#   sh "$T/gate-run.sh" <log> sh "$T/wasm-slim.sh" <package> [shared|small] [link|names]
# shared keeps the settings every prototype component build has, so the units of the shared lane are reused. small also compiles every package outside the hub
# workspace without debug assertions and overflow checks, as units of their own beside the shared ones. names links the same libraries again keeping function
# names and attributes the code per crate. The capture lands in 🗑️generated/wasm-pdf/<package>.json.
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; package="$1"; variant="${2:-shared}"; mode="${3:-link}"
[ -n "$package" ] || { echo "usage: wasm-slim.sh <package> [shared|small] [link|names]"; exit 2; }
cd "$T/../../../../../../.." || exit 1
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}" SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_BUILD_BUDGET_MS=0 CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
export CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected
work="$T/🗑️generated/wasm-pdf"; mkdir -p "$work"
for manifest in Cargo.toml "🧰️framework/Cargo.toml" "🌎️hub/Cargo.toml" "✏️s/Cargo.toml" "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml"; do
  echo "=== lock $manifest"
  repo cargo --store=shared --configuration=prototype -- metadata --locked --format-version 1 --manifest-path "$manifest" >/dev/null 2>&1 || repo cargo --store=shared --configuration=prototype -- update --workspace --offline --manifest-path "$manifest" >/dev/null || exit 1
done
# The tool picks a free lane whose recorded workspace and crate set match the request ("warm"): ours is a copy-on-write clone recorded for exactly this package, so the note lane is only ever read.
store="$SEMIO_MACHINE_STATE_DIRECTORY/b/r/m"; lane="$store/u/l/p17ed1"; keep="$store/pdf-lane-keep"; key="$(printf '["%s"]' "$package" | shasum -a 256 | cut -c1-12)"
free() { df -g "$store" | awk 'NR==2 {print $4}'; }
[ "$(free)" -ge 10 ] || { echo "only $(free) GB free, 8 GB stay free and the build needs about 4"; exit 1; }
if ! { [ -d "$lane/wasm32-wasip2" ] && grep -q "\"crateKey\":\"$key\"" "$lane/lane.json"; }; then
  [ -d "$lane" ] && mv "$lane" "$store/pdf-lane-old-$(date +%s)"
  source="$keep"; [ -d "$source/wasm32-wasip2" ] || source="$store/note-lane-keep"
  [ -d "$source/wasm32-wasip2" ] || { echo "no kept lane to clone"; exit 1; }
  cp -cRp "$source" "$lane" || exit 1
  echo "cloned $source into $lane"
fi
python3 - "$lane/lane.json" "$package" "$key" <<'PY' || exit 1
import glob, json, os, sys, time
path, package, key = sys.argv[1:4]
for ledger in glob.glob(os.path.join(os.path.dirname(path), "t-*", "lane.ledger")):
    row = json.load(open(ledger))
    row = {"version": 1, "targetDirectory": os.path.realpath(os.path.dirname(ledger)), "sharedBuild": row["sharedBuild"]}
    open(ledger, "w", encoding="utf8").write(json.dumps(row, separators=(",", ":"), ensure_ascii=False) + "\n")
record = json.load(open(path))
record.update(id="p17ed1", usedMs=int(time.time() * 1000), flavour="prototype", crateKey=key, crates=[package])
record.pop("session", None); record.pop("agent", None)
json.dump(record, open(path, "w"), separators=(",", ":"))
PY
case "$variant" in shared) set -- ;; small) set -- --config 'profile.dev.package."*".debug-assertions=false' --config 'profile.dev.package."*".overflow-checks=false' ;; *) echo "unknown variant $variant"; exit 2 ;; esac
while IFS= read -r setting; do set -- "$@" --config "$setting"; done < "$T/component-profile.txt"
set -- --manifest-path "🌎️hub/Cargo.toml" -p "$package" --lib --target wasm32-wasip2 "$@"
if [ "$mode" = names ]; then capture="$work/$package-names.json"; set -- rustc "$@" -- -C strip=debuginfo; else capture="$work/$package.json"; set -- build "$@" --keep-going; fi
log="$work/$package.log"; attempt=0
tree() { for each in $(pgrep -P "$1"); do tree "$each"; done; kill "$1" 2>/dev/null; }
stop() { tree "$child"; wait "$child" 2>/dev/null; grep -a 'building in lane' "$log" | head -2; grep -a '^ *Compiling' "$log" | head -8; echo "STOPPED: $1 LOG $log"; exit 9; }
while :; do
  attempt=$((attempt + 1)); if [ -f "$capture" ]; then mv -f "$capture" "$capture.previous"; fi
  repo capacity run --memory="${PDF_BUILD_MEGABYTES:-3072}" --cpu=3 --jobs=3 -- repo cargo --store=shared --configuration=prototype --parallelism=3 --capture="$capture" -- "$@" > "$log" 2>&1 & child=$!
  trap 'tree "$child"; exit 143' INT TERM
  while kill -0 "$child" 2>/dev/null; do
    chosen="$(grep -a -m1 'building in lane' "$log")"
    case "$chosen" in ""|*"building in lane p17ed1 (warm)"*) ;; *) stop "the tool chose another lane" ;; esac
    if [ "$variant" = shared ] && [ -z "$PDF_ALLOW_COLD" ] && grep -aqE '^ *Compiling (proc-macro2|syn|serde) v' "$log"; then stop "third-party units are compiling, the lane is cold"; fi
    [ "$(free)" -ge 8 ] || stop "less than 8 GB free"
    sleep 5
  done
  wait "$child"; code=$?
  [ "$code" = 0 ] && break
  [ "$attempt" -lt 5 ] && grep -aq 'admission-tempfail' "$log" && ! grep -aqE '^error\[E[0-9]+\]|due to [0-9]+ previous error' "$log" || break
  echo "attempt $attempt ended on temporary memory refusals only, running again"
done
grep -aE '^error|^ *--> |could not compile|Finished|cores granted|building in lane|^First failure' "$log" | head -80 | cut -c1-300
[ "$code" = 0 ] || { echo "EXIT $code LOG $log"; exit "$code"; }
grep -aq 'building in lane p17ed1' "$log" || { echo "STOPPED: the log names no lane LOG $log"; exit 9; }
[ -d "$keep" ] && mv "$keep" "$keep-$(date +%s)"
cp -cRp "$lane" "$keep" && echo "kept $keep"
repo tools exec --light bun -- "$T/stage-component.ts" linked "$package" "$capture" "${capture%.json}.wasm" || exit 3
if [ "$mode" = names ]; then python3 "$T/WAVE-3/slim/attribute-names.py" "${capture%.json}.wasm" > "$work/$package-attribution.txt" && head -45 "$work/$package-attribution.txt" || exit 4; fi
ls -l "${capture%.json}.wasm"; echo "EXIT 0 LOG $log"
