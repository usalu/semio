#!/bin/sh
# 🚦️ One cargo at a time on this machine: cargo-gate.sh <log name> <cargo arguments…>
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; name="$1"; shift
export LC_ALL=en_US.UTF-8 SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never CARGO_BUILD_JOBS=3
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}"
export SEMIO_PDF_CORPUS="${SEMIO_PDF_CORPUS:-$T/🗑️generated/fixtures/corpus}" SEMIO_REDACTION_OUTPUT="$T/🗑️generated/redaction"
mkdir -p "$SEMIO_REDACTION_OUTPUT" "$T/🗑️generated/cargo"; lock="$T/🗑️generated/cargo/lock"
queue="$T/🗑️generated/cargo/queue"; mkdir -p "$queue"; turn="${CARGO_GATE_PRIORITY:-5}-$(date +%s)-$$"; echo "$name" > "$queue/$turn"
trap 'rm -f "$queue/$turn"' EXIT; trap 'exit 143' INT TERM
while :; do
  for waiting in "$queue"/*; do kill -0 "${waiting##*-}" 2>/dev/null || rm -f "$waiting"; done
  holder="$(cat "$lock/pid" 2>/dev/null || true)"; if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then rm -rf "$lock"; fi
  first="$(ls "$queue" | sort | head -1)"; if [ "$first" = "$turn" ] && mkdir "$lock" 2>/dev/null; then break; fi
  sleep 2
done
echo $$ > "$lock/pid"; echo "$name" > "$lock/name"; rm -f "$queue/$turn"; trap 'rm -rf "$lock"' EXIT; child=""; trap '[ -n "$child" ] && kill "$child" 2>/dev/null; exit 143' INT TERM
cd "$T/../../../../../../.." || exit 1
[ -n "${CARGO_GATE_STAMP:-}" ] && touch "$CARGO_GATE_STAMP"; log="$T/🗑️generated/cargo/$name.log"
run() {
  while :; do
    repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$@" & child=$!; again=0
    while kill -0 "$child" 2>/dev/null; do
      if tail -c 1500 "$log" | LC_ALL=C awk '/\[gate\] fresh start/{f=0} /running the build again in/{f=1} END{exit !f}'; then again=1; kill "$child"; break; fi
      sleep 4
    done
    wait "$child"; status=$?
    [ "$again" = 1 ] || return "$status"
    echo "[gate] fresh start: a retry inside one run keeps its dead memory reservation"; sleep 20
  done
}
split() {
  packages=""; rest=0; count=$#; code=0
  while [ "$count" -gt 0 ]; do
    value="$1"; shift; count=$((count - 1))
    if [ "$rest" = 0 ] && [ "$value" = "-p" ]; then packages="$packages $1"; shift; count=$((count - 1)); continue; fi
    if [ "$value" = "--" ] && [ "$rest" = 0 ]; then rest=1; set -- "$@" "@PACKAGE@"; fi
    set -- "$@" "$value"
  done
  [ "$rest" = 1 ] || set -- "$@" "@PACKAGE@"
  for package in $packages; do one "$package" "$@" || code=$?; done
  return "$code"
}
one() {
  chosen="$1"; shift; left=$#
  while [ "$left" -gt 0 ]; do
    value="$1"; shift; left=$((left - 1))
    if [ "$value" = "@PACKAGE@" ]; then set -- "$@" -p "$chosen"; else set -- "$@" "$value"; fi
  done
  echo "=== $chosen"; run "$@"
}
several=0; for argument in "$@"; do [ "$argument" = "--" ] && break; [ "$argument" = "-p" ] && several=$((several + 1)); done
if [ "$1" = test ] && [ "$several" -gt 1 ]; then split "$@" >"$log" 2>&1; code=$?; else run "$@" >"$log" 2>&1; code=$?; fi
grep -aE '^===|^error|^First failure|^NOT RUN|^test result|[.][.][.] FAILED|panicked at|could not compile' "$log" | awk '!seen[$0]++' | head -80
echo "EXIT $code LOG $log"; exit $code
