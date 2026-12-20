#!/bin/bash
# 🏗️ Builds the independent play component passes on fleet workers with the remote operation `cargo build`
# (wasm32-wasip2, release, locked) and returns the .wasm files through the content store into the folder the
# play assembly reads: 🗑️generated/play-native/<pass>/t/wasm32-wasip2/release/*.wasm (see modules.ts there).
#
# usage: play-remote-cargo.sh [--parallel <n>] [--on <worker|any>] [<pass>...]    (default: every pass below, 6 at a time)
# passes: w-puzzle (the puzzle engine, wasm32-unknown-unknown, into 🗑️generated/play-native/m/w-puzzle/t where engines.ts reads it), p-hub1, p-hub2 (the 41 independent hub components, in two requests: the workers' policy of the first rollout allowed 1024 argument characters, the policy now allows 8192) and p-10 ... p-27 (extension workspaces, list: 🗑️generated/play-native/passes2.list)
# results: 🗑️generated/remote-cargo/results.tsv (pass, worker, seconds, exit, attempts, files), logs 🗑️generated/remote-cargo/<pass>.log
# a pass is retried when no worker could take it (exit 2) or the worker's Cargo gate refused to launch (status 2, 69, 75: custody, capacity), never when the build itself failed (status 101) except for a stale
# Cargo.lock, which is refreshed once with the sanctioned `repo cargo update --workspace` and then pinned anew.
cd "$(git rev-parse --show-toplevel)" || exit 2
TICKET="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
G="$TICKET/🗑️generated"; OUT="$G/remote-cargo"; NATIVE="$G/play-native"
PARALLEL=6; ON=any
while [ "${1:0:2}" = "--" ]; do
  case "$1" in
    --parallel) PARALLEL=$2; shift 2;;
    --on) ON=$2; shift 2;;
    *) echo "unknown option $1" >&2; exit 2;;
  esac
done
mkdir -p "$OUT"; AVOID="$OUT/avoid.txt"; touch "$AVOID"
REPO=(env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo)

roster() {
  "${REPO[@]}" remote-execution status 2>/dev/null | python3 -c "
import sys, json
text = sys.stdin.read()
try:
    workers = json.loads(text[text.index('{'):])['server']['workers']
except Exception:
    sys.exit(0)
for worker in sorted(workers, key=lambda row: row['origin']):
    if worker['origin'] != 'g1-server' and not worker.get('draining') and worker.get('lastSeenSeconds', 999) < 60 and worker.get('headroom') is True and any(p['name'] == 'semio-operation' and p['value'] == 'cargo' for p in worker.get('properties', [])):
        print(worker['origin'])"
}

pick() {
  [ "$ON" != any ] && { echo "$ON"; return; }
  local known=() name; while IFS= read -r name; do known+=("$name"); done < <(roster | grep -vxFf "$AVOID" 2>/dev/null)
  [ ${#known[@]} -eq 0 ] && { echo any; return; }
  echo "${known[$((($(echo "$1" | cksum | cut -d' ' -f1) + $2) % ${#known[@]}))]}"
}

claim() {
  mkdir -p "$OUT/claims" "$OUT/cool"
  [ "$ON" != any ] && { echo "$ON"; return; }
  local candidate tries=0 name
  while :; do
    while IFS= read -r candidate; do
      [ -n "$(find "$OUT/cool" -name "$candidate" -mmin -3 2>/dev/null)" ] && continue
      mkdir "$OUT/claims/$candidate" 2>/dev/null && { echo "$candidate"; return; }
    done < <(roster | grep -vxFf "$AVOID" 2>/dev/null | awk -v s="$RANDOM" 'BEGIN{srand(s)}{print rand()"\t"$0}' | sort | cut -f2)
    tries=$((tries + 1)); [ $tries -gt 40 ] && { echo any; return; }; sleep 15
  done
}

table() {
  local names; names=$(sed 's/-p //g' "$G/play-indep/hub-subset.args" | tr -s ' \n' '\n' | grep .)
  echo -e "p-hub1\t🌎️hub\t$(echo "$names" | sed -n '1,21p' | paste -sd, -)\twasm32-wasip2\t$NATIVE/p-hub1/t"
  echo -e "p-hub2\t🌎️hub\t$(echo "$names" | sed -n '22,$p' | paste -sd, -)\twasm32-wasip2\t$NATIVE/p-hub2/t"
  echo -e "w-puzzle\t🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust\tsemio-hub-puzzle-component\twasm32-unknown-unknown\t$NATIVE/m/w-puzzle/t"
  while IFS=$'\t' read -r name manifest packages; do
    case "$name" in p-1[0-9]|p-2[0-9]) ;; *) continue;; esac
    relative="${manifest#"$PWD"/}"
    echo -e "$name\t$(dirname "$relative")\t$(echo "$packages" | sed 's/-p //g' | tr -s ' ' ',' | sed 's/,$//')\twasm32-wasip2\t$NATIVE/$name/t"
  done < "$NATIVE/passes2.list"
}

one() {
  local target name=$1 workspace=$2 packages=$3 triple=$4 output=$5 log="$OUT/$1.log" attempt=0 locks=0 returns=0 began worker seconds code files
  began=$(date +%s); : > "$log"
  while :; do
    attempt=$((attempt + 1))
    target=$(claim "$name" "$attempt")
    "${REPO[@]}" fleet run --on="$target" cargo build --configuration=release --target="$triple" --packages="$packages" --output="$output" "$workspace" >> "$log" 2>&1
    code=$?
    rmdir "$OUT/claims/$target" 2>/dev/null
    [ $code -eq 2 ] && touch "$OUT/cool/$target"
    [ $code -eq 0 ] && break
    if [ $code -eq 1 ] && grep -q "cannot update the lock file" "$log" && [ $locks -lt 1 ]; then
      locks=$((locks + 1)); echo "[lock refresh $(date -u +%FT%TZ)]" >> "$log"
      "${REPO[@]}" cargo --store=shared --configuration=release -- update --workspace --manifest-path "$workspace/Cargo.toml" >> "$log" 2>&1; continue
    fi
    if [ $code -eq 1 ] && tail -c 3000 "$log" | grep -qE "ended with status (2|69|75):|custody refused|implementation-stale|Tool execution failed: Ledger|SQLITE_BUSY|database is locked" && [ $attempt -lt 30 ]; then grep -oE "accepted by [A-Za-z0-9._-]+" "$log" | tail -1 | awk '{print $NF}' | sed 's/\.$//' >> "$AVOID"; echo "[retry $attempt launch refused on the worker $(date -u +%FT%TZ)]" >> "$log"; sleep 30; continue; fi
    if [ $code -eq 1 ] && tail -c 3000 "$log" | grep -q "artifacts of the operation could not be returned" && [ $returns -lt 3 ]; then returns=$((returns + 1)); echo "[retry $attempt artifacts not returned $(date -u +%FT%TZ)]" >> "$log"; sleep 30; continue; fi
    if [ $code -eq 2 ] && [ $attempt -lt 200 ]; then echo "[retry $attempt no worker $(date -u +%FT%TZ)]" >> "$log"; sleep 30; continue; fi
    break
  done
  worker=$(grep -oE "(accepted by|finished on) [A-Za-z0-9._-]+" "$log" | tail -1 | awk '{print $NF}' | sed 's/\.$//')
  seconds=$(($(date +%s) - began))
  files=$(find "$output/$triple/release" -name '*.wasm' 2>/dev/null | wc -l | tr -d ' ')
  echo -e "$name\t${worker:--}\t$seconds\t$code\t$attempt\t$files" >> "$OUT/results.tsv"
}

WANT=" $* "
while IFS=$'\t' read -r name workspace packages triple output; do
  [ $# -eq 0 ] || [[ "$WANT" == *" $name "* ]] || continue
  while [ "$(jobs -rp | wc -l)" -ge "$PARALLEL" ]; do sleep 5; done
  one "$name" "$workspace" "$packages" "$triple" "$output" &
  sleep 8
done < <(table)
wait
echo "done $(date -u +%FT%TZ)" >> "$OUT/results.tsv"
