#!/usr/bin/env bash
# 🔍️ Whole-Hub release check with --keep-going; tooling failures from concurrent live edits are retried, Rust results end the loop.
W="$(cd "$(dirname "$0")/../../../../../../.." && pwd)"; T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
export PATH="$G/launcher/bin:$PATH"; cd "$W" || exit 1
for attempt in $(seq 1 30); do
  log="$G/hub-release-check-keepgoing.log"
  repo cargo --lang=en --store=shared --configuration=release -- check --keep-going --manifest-path "$W/🌎️hub/📦️packages/🦀️rust/Cargo.toml" --message-format=short >"$log" 2>&1
  status=$?
  if [ $status -eq 0 ] || grep -qE '^error\[E[0-9]+\]|could not compile' "$log"; then echo "check exit $status attempt $attempt"; exit $status; fi
  cp "$log" "$G/hub-release-check-keepgoing-attempt$attempt.log"; echo "tooling failure attempt $attempt"; sleep 30
done
