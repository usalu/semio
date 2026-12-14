#!/usr/bin/env bash
# 🔁️ Capture a fresh signed Hub cut, launch the retained signed supervisor on it, release the capture hold once adopted.
set -u
W="$(cd "$(dirname "$0")/../../../../../../.." && pwd)"
T="$(cd "$(dirname "$0")" && pwd)"
G="$T/🗑️generated"
export PATH="$HOME/.local/bin:$PATH"
stamp="$(date -u +%Y%m%dT%H%M%SZ)"
cap="$G/capture-signed-current-$stamp.log"
cd "$W" || exit 1
digest=""
root=""; [ -n "${REUSE_DIGEST:-}" ] && for base in "$HOME/.lv/o/3f08/c" "$HOME/.l/3f08/c"; do [ -d "$base/${REUSE_DIGEST:0:12}" ] && { root="$base/${REUSE_DIGEST:0:12}"; break; }; done
quiet(){ [ -z "$(find 🧰️framework ✏️s 🌎️hub -name "🦀️.rs" -mmin -3 -not -path "*/node_modules/*" -not -path "*/target/*" 2>/dev/null | head -1)" ]; }
[ -z "$root" ] && for _ in $(seq 1 30); do quiet && break; echo "live Rust sources changed in the last 3 min; waiting for a quiet tree before capture"; sleep 30; done
if [ -n "$root" ]; then
  repo capacity run --memory=512 -- repo tools exec --light bun -- "$T/hold-signed-source-cut.mjs" "$root" "$REUSE_DIGEST" >"$cap" 2>&1 &
else
  repo capacity run --memory=1280 -- repo tools exec --light bun -- "$T/capture-hub-source-cut.mjs" "$W" >"$cap" 2>&1 &
fi
cpid=$!
while kill -0 "$cpid" 2>/dev/null; do
  digest="$(grep -oE '"kind":"hub-signed-cut-(held|renewed)"[^}]*' "$cap" | grep -o '"digest":"[a-f0-9]\{64\}"' | grep -o '[a-f0-9]\{64\}' | tail -1)"
  [ -n "$digest" ] && break
  sleep 5
done
[ -z "$digest" ] && { echo "capture ended without digest"; exit 1; }
echo "cut $digest"
sup="$G/retained-signed-exact-$stamp.log"
repo capacity run --memory=${SIGNED_MEMORY:-6144} --jobs=${SIGNED_JOBS:-2} -- repo tools exec --light bun -- "$T/supervisor.mjs" "--retained-hub=$digest" >"$sup" 2>&1 &
spid=$!
echo "$spid" >"$G/retained-signed-exact-$stamp.pid"
for _ in $(seq 1 120); do
  kill -0 "$spid" 2>/dev/null || break
  f="$(ls -t "$G"/supervisor-*-hub.log 2>/dev/null | head -1)"
  [ -n "$f" ] && [ "$f" -nt "$cap" ] && grep -q 'artifact\|Compiling\|\[phase\]' "$f" && break
  sleep 10
done
kill -TERM "$cpid" 2>/dev/null
wait "$spid"
echo "supervisor exit $?"
