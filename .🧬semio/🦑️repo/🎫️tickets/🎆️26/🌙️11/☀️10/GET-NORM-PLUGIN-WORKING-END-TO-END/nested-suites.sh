#!/bin/bash
T="$(cd "$(dirname "$0")" && pwd)"
G="$T/🗑️generated/nested"
N="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm"
mkdir -p "$G"
LIST="${NESTED_SUITES:-🏭️bridge:bridge 🗿️artifacts/🪶️en1999:en1999 🗿️artifacts/📇️iso16757:iso16757 🗿️artifacts/⚡️din18599:din18599 🗿️artifacts/🔩️en1993:en1993 🗿️artifacts/🏭️vdi3805:vdi3805 🗿️artifacts/🌍️en1997:en1997 🗿️artifacts/🪨️en1996:en1996 🗿️artifacts/🏛️en1992:en1992 🗿️artifacts/🧩️en1994:en1994 🗿️artifacts/🏋️en1991:en1991 🗿️artifacts/🫨️en1998:en1998 🗿️artifacts/🧱️din4108:din4108 🗿️artifacts/🪵️en1995:en1995 🗿️artifacts/⚖️en1990:en1990}"
log() { echo "$(date +%T) $*" >>"$G/seq.log"; }

counts() { cat "$G/$1.out" "$G/$1.doc.out" 2>/dev/null | grep -h '^test result' | awk '{p+=$4;f+=$6} END{print "passed="p+0" failed="f+0}'; }

framework_break() {
  local name="$1" crate path latest
  latest=$(awk '/Another process kept editing/ {attempt=""} /^(Rust source|error: could not compile|error: test failed|error: [0-9]+ targets? failed)/ {attempt=attempt $0 "\n"} END {printf "%s", attempt}' "$G/$name.err")
  path=$(grep -m1 -oE '^Rust source [^:]+' <<< "$latest" | sed 's/^Rust source //')
  if [ -n "$path" ]; then
    case "$path" in *📕️norm/*) return 1;; esac
    echo "source-admission:$path"; return 0
  fi
  crate=$(grep -m1 -oE 'could not compile `[^`]+`' <<< "$latest" | sed 's/.*`\(.*\)`/\1/')
  [ -z "$crate" ] && return 1
  path=$(grep -m1 -E "Compiling $crate v[0-9.]+ \(" "$G/$name.err" | sed 's/.*(\(.*\))/\1/')
  case "$path" in "$N"/*|"") return 1;; esac
  echo "$crate"
}

probe() {
  local plugin="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust"
  cd "$plugin" || return 99
  until repo capacity run --memory=1536 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --offline --lib --manifest-path "$plugin/Cargo.toml" >"$G/probe.out" 2>"$G/probe.err"; do
    log "probe failed: $(grep -m1 -E '^(error|Rust source)' "$G/probe.err" | cut -c1-160); retry in 5 min"
    sleep 300
  done
}

has_doc_tests() {
  [ -f "$N/$1/Cargo.toml" ] && ! grep -q '^\[lib\]' "$N/$1/Cargo.toml" && grep -q '^\[\[bin\]\]' "$N/$1/Cargo.toml" && return 1
  grep -rE --include='*.rs' '^\s*//[/!]\s*```rust' "$N/$1" 2>/dev/null | grep -qvE 'ignore|no_run|text'
}

run_one() {
  local dir="$1" name="$2" rc doc
  cd "$N/$dir" || return 99
  repo capacity run --memory=${MEM:-2600} --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --offline --locked --workspace --no-fail-fast --all-targets >"$G/$name.out" 2>"$G/$name.err"
  rc=$?
  if has_doc_tests "$dir"; then
    repo capacity run --memory=${MEM:-2600} --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --offline --locked --workspace --no-fail-fast --doc >"$G/$name.doc.out" 2>"$G/$name.doc.err"
    doc=$?; [ $rc -eq 0 ] && rc=$doc
  fi
  return $rc
}

queue=($LIST); retried=""
i=0
while [ $i -lt ${#queue[@]} ]; do
  entry="${queue[$i]}"; i=$((i+1))
  dir="${entry%%:*}"; name="${entry##*:}"
  nb=$(eval echo \${nb_$name:-0}); now=$(date +%s); [ "$nb" -gt "$now" ] && sleep $((nb-now))
  if grep -qx "$name" "$T/nested-hold.txt" 2>/dev/null; then
    log "hold $name (listed in nested-hold.txt); requeued at end after 30 min"
    queue+=("$entry"); eval "nb_$name=$(( $(date +%s) + 1800 ))"; continue
  fi
  probe
  log "start $name"
  run_one "$dir" "$name"; rc=$?
  echo "$rc" >"$G/$name.rc"
  if [ $rc -ne 0 ] && crate=$(framework_break "$name") && [ "$(eval echo \${br_$name:-0})" -lt 3 ]; then
    eval "br_$name=$(( $(eval echo \${br_$name:-0}) + 1 ))"; log "$name rc=$rc framework-break $crate; requeued at end after 30 min"
    cp "$G/$name.err" "$G/$name.break.err"
    queue+=("$entry"); eval "nb_$name=$(( $(date +%s) + 1800 ))"; continue
  fi
  log "$name rc=$rc $(counts "$name")"
done
log "all done"
