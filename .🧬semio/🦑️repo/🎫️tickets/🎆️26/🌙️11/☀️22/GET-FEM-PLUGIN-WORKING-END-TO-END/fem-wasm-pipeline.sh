#!/usr/bin/env bash
# 🏭️ Native FEM component pipeline: non-incremental wasm build (thin LTO + incremental left undefined `.llvm.*` symbols after disk-full crashes), retried across peers' transient breakage, then describe + materialize + restart of both vite servers.
# Usage: [FEM_JOBS=4] [FEM_PROFILE=browser] fem-wasm-pipeline.sh [attempts] [--no-publish|--publish-only]  (FEM_JOBS caps rustc parallelism: the Windows workers bugcheck under a full build plus a browser matrix)
D="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️25/GET-FEM-3D-WORKING-END-TO-END-ON-EVERY-FEATURE"
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/pipe"; P="${FEM_PROFILE:-prototype}"; case "$P" in prototype) WD=wd; CFG="$D/native-fem-profile.toml";; browser-small) WD=ws; CFG="$T/native-fem-fast-profile.toml";; *) WD=wf; CFG="$T/native-fem-fast-profile.toml";; esac
[ "$P" = prototype ] || G="$G-$P"
mkdir -p "$G" /c/t/$WD /c/t/${WD}b /c/t/wdtmp
R=/c/semio
export TMP='C:\t\wdtmp' TEMP='C:\t\wdtmp' TMPDIR='C:\t\wdtmp' CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR="$(cygpath -w /c/t/$WD)" CARGO_BUILD_BUILD_DIR="$(cygpath -w /c/t/${WD}b)" FEM_WASM="$(cygpath -w /c/t/$WD/wasm32-wasip2/$P/semio_hub_fem_component.wasm)"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= SEMIO_BUILD_MODE=prototype RUST_MIN_STACK=134217728
export CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected
free_gb() { df -BG --output=avail /c | tail -1 | tr -dc 0-9; }
[ "$(free_gb)" -lt 30 ] && { echo "low disk $(free_gb) GB: dropping native lanes idle for a day $(date +%H:%M)" >> "$G/attempts.log"; find /c/t -mindepth 1 -maxdepth 1 -type d ! -name wd ! -name wdb ! -name wf ! -name wfb ! -name ws ! -name wsb ! -name wdtmp -mtime +0 -exec rm -rf {} +; }
if [ "$2" != "--publish-only" ]; then
rm -rf /c/t/${WD}b/wasm32-wasip2/$P/incremental
wipe_fem() { rm -rf /c/t/${WD}b/wasm32-wasip2/$P/build/semio-hub-fem-* /c/t/${WD}b/wasm32-wasip2/$P/deps/*semio_hub_fem* /c/t/${WD}b/wasm32-wasip2/$P/.fingerprint/semio-hub-fem-*; }
wipe_fem
F=/c/t/${WD}b/.build-in-flight; boot=$(powershell -NoProfile -c "[int64](((Get-CimInstance Win32_OperatingSystem).LastBootUpTime.ToUniversalTime())-[datetime]'1970-01-01').TotalSeconds" | tr -d '\r')
[ -f "$F" ] && [ -n "$boot" ] && [ "$(stat -c %Y "$F")" -lt "$boot" ] && { echo "build cut off by a reboot: wiping the wasm and host prototype lanes $(date +%H:%M)" >> "$G/attempts.log"; rm -rf /c/t/${WD}b/wasm32-wasip2/$P /c/t/$WD/wasm32-wasip2/$P /c/t/${WD}b/$P /c/t/$WD/$P; }
touch "$F" /c/t/wdtmp/pipeline-$P.stamp
for i in $(seq 1 "${1:-40}"); do
  echo "attempt $i start $(date +%H:%M)" >> "$G/attempts.log"
  (cd "$R/🌎️hub" && cargo build --offline -j "${FEM_JOBS:-4}" --manifest-path "$R/🌎️hub/Cargo.toml" --profile "$P" --target wasm32-wasip2 \
    -p semio-hub-fem-component --lib --config "$(cygpath -m "$CFG")") > "$G/wasm.log" 2>&1
  rc=$?; echo "rc=$rc" >> "$G/wasm.log"
  [ $rc -eq 0 ] && { rm -f "$F"; echo "attempt $i rc=0 $(date +%H:%M)" >> "$G/attempts.log"; break; }
  echo "attempt $i failed $(date +%H:%M): $(grep -a -m3 -E '^error(\[E[0-9]+\])?:|rust-lld: error' "$G/wasm.log" | cut -c1-300 | tr '\n' ' ')" >> "$G/attempts.log"
  grep -aq "rust-lld: error\|not enough space\|unexpectedly panicked" "$G/wasm.log" && wipe_fem
  grep -aoE "corrupt (PDB )?file '[^']+'" "$G/wasm.log" | sed -E "s/^corrupt (PDB )?file '//; s/'$//" | while read -r f; do d=$(dirname "$(cygpath -u "$f")"); case "$d" in */out) d=$(dirname "$d");; esac; echo "corrupt artifact after a crash: wiping $d $(date +%H:%M)" >> "$G/attempts.log"; rm -rf "$d"; done
  grep -aq "failed to write .*Cargo.lock" "$G/wasm.log" && { sleep 10; continue; }
  sleep 120
done
[ $rc -eq 0 ] || exit 1
fi
mapfile -t RL < <(find /c/t/${WD}b/wasm32-wasip2/$P/build -name '*.rlib' -newer /c/t/wdtmp/pipeline-$P.stamp)
[ "$2" = "--publish-only" ] || [ ${#RL[@]} -gt 0 ] || { echo "locals guard found no rebuilt rlibs $(date +%H:%M)" >> "$G/attempts.log"; exit 1; }
[ ${#RL[@]} -eq 0 ] || bash "$T/wasm-locals-guard.sh" 40000 "${RL[@]}" > "$G/locals-guard.out" 2>&1 || { echo "locals guard failed $(date +%H:%M): $(tail -3 "$G/locals-guard.out" | tr -s '[:space:]' ' ')" >> "$G/attempts.log"; exit 1; }
[ "$2" = "--no-publish" ] && exit 0
for j in 1 2 3 4 5 6; do bash "$D/describe-fem.sh" > "$G/describe.out" 2>&1 && break; echo "describe attempt $j failed $(date +%H:%M)" >> "$G/attempts.log"; [ $j -eq 6 ] && exit 1; sleep 20; done
for p in 6086 6087; do powershell -NoProfile -c "Get-NetTCPConnection -LocalPort $p -State Listen -ErrorAction SilentlyContinue | % { Stop-Process -Id \$_.OwningProcess -Force }"; done
serve() { for k in 1 2 3 4 5 6; do bash "$D/native-fem-dev.sh" "serve$1"; for i in $(seq 1 45); do curl -s -o /dev/null -w "%{http_code}" "http://127.0.0.1:$2/" | grep -q 200 && return 0; sleep 2; done; echo "serve$1 attempt $k failed $(date +%H:%M): $(tail -2 "$D/🗑️generated/nfd-serve$1.log" | tr -s '[:space:]' ' ' | cut -c1-300)" >> "$G/attempts.log"; sleep 20; done; return 1; }
sleep 2; serve 2d 6086 && serve 3d 6087 || { echo "serve failed $(date +%H:%M)" >> "$G/attempts.log"; exit 1; }
bash "$(dirname "${BASH_SOURCE[0]}")/matrix-v3/serve-viewers.sh" stop; bash "$(dirname "${BASH_SOURCE[0]}")/matrix-v3/serve-viewers.sh" start || echo "viewers failed $(date +%H:%M)" >> "$G/attempts.log"
echo "published $(date +%H:%M)" >> "$G/attempts.log"
