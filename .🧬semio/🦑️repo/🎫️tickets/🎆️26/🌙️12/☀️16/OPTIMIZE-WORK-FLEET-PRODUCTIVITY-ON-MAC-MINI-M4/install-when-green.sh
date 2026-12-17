#!/bin/sh
# 🟢 Polls until semio-framework-repo-cli compiles (path-only lock refresh first), then runs the repo install once; logs to $LOG.
root=/Users/ueli/Documents/semio
LOG=${LOG:-/private/tmp/claude-501/s/403530467911/scratchpad/install-when-green.log}
export RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER=
cd "$root" || exit 1
i=0
while [ $i -lt ${ROUNDS:-36} ]; do
  i=$((i+1))
  cp Cargo.lock /private/tmp/claude-501/s/403530467911/scratchpad/lock.before
  cargo metadata --format-version 1 --manifest-path Cargo.toml >/dev/null 2>&1
  changed=$(python3 - <<'P'
import re
def reg(p):
  t=open(p).read();out=set()
  for b in t.split('[[package]]')[1:]:
    if 'source = "registry' in b or 'source = "git' in b:
      n=re.search(r'name = "([^"]+)"',b).group(1);v=re.search(r'version = "([^"]+)"',b).group(1);c=re.search(r'checksum = "([^"]+)"',b);out.add((n,v,c.group(1) if c else None))
  return out
print(len(reg('/private/tmp/claude-501/s/403530467911/scratchpad/lock.before')^reg('/Users/ueli/Documents/semio/Cargo.lock')))
P
)
  if [ "$changed" != "0" ]; then cp /private/tmp/claude-501/s/403530467911/scratchpad/lock.before Cargo.lock; echo "$(date +%T) round $i: registry entries would change, lock restored" >>"$LOG"; sleep 300; continue; fi
  if CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check cargo check --locked -j 6 -p semio-framework-repo-cli --lib --bins >/dev/null 2>&1; then
    echo "$(date +%T) round $i: repo-cli compiles, installing" >>"$LOG"
    unset RUSTC CARGO_BUILD_RUSTC RUSTC_WRAPPER CARGO_BUILD_RUSTC_WRAPPER
    timeout 5400 repo run repo-mcp:install >>"$LOG" 2>&1; echo "$(date +%T) install exit $?" >>"$LOG"; exit 0
  fi
  echo "$(date +%T) round $i: repo-cli does not compile yet" >>"$LOG"
  sleep 300
done
echo "$(date +%T) gave up after $i rounds" >>"$LOG"
