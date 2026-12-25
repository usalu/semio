#!/bin/zsh
# 🚀️ Builds the wfc static site in release into a scratch folder: sync, locks, the two browser engines, the component core, the web half.
# Usage: site-release.sh [--dry-run] [--force] [--fetch-bindgen] [--prepare] [--stage=core-dependencies|link|graph]
# --stage=graph checks and builds the node graph engine only.
# --stage=link syncs, builds the core (linked), checks the release lane, records the digests of the linked sources and stops.
# An engine is skipped while the sources cargo listed for its artifact are unchanged (site-engine-stale.py).
# --stage=core-dependencies builds the core's dependencies first and only then an engine whose sources changed. It links no core.
# --prepare only builds what can run ahead: both engines and the core's dependencies that no wfc crate is below. It links no core.
# It runs `cargo check` before each engine build and for the whole core, so compile errors show before the last window.
# Stops at the first error and below SITE_FLOOR_GB (6) free. A finished stage is skipped while its inputs are unchanged.
# --fetch-bindgen downloads the official wasm-bindgen release of the version in Cargo.lock (8 MB) when none is found.
# Environment, all optional: SITE_STORE=live (units in the live store instead), SITE_FLOOR_GB, SITE_JOBS (cargo jobs), SITE_SYNC=off (leave serve2 as it is), SITE_ENGINES=off (no engine rebuild after the dependencies), SITE_BUSY=allow (beside another cargo run), SEMIO_TOOL_WASM_BINDGEN,
# SITE_HOLD="<crate>…" (--prepare leaves these and everything above them out).
# The build store is the serving copy's own (`repo --repo=serve2`, its Cargo home and lanes), so housekeeping of the live store cannot take its units.
# Result: ~/.cache/semio-wfc/site-release/site. Nothing is written into the site repository, committed or pushed.
export LC_ALL=en_US.UTF-8
here=${0:A:h}; live=/Users/ueli/Documents/semio; base=$HOME/.cache/semio-wfc; copy=$base/serve2; work=$base/site-release
logs="$here/🗑️generated/site-release"
die() { print -u2 -- "stopped: $1"; exit 1 }
dry=off; force=off; fetch=off; prepare=off; only=all
for option in "$@"; do
  case $option in --dry-run) dry=on ;; --force) force=on ;; --fetch-bindgen) fetch=on ;; --prepare) prepare=on ;; --stage=core-dependencies) prepare=on; only=deps ;; --stage=link) only=link ;; --stage=graph) only=graph ;; *) die "usage: site-release.sh [--dry-run] [--force] [--fetch-bindgen] [--prepare]" ;; esac
done
floor=${SITE_FLOOR_GB:-6}; parallel=(); [ -z "$SITE_JOBS" ] || parallel=(--jobs $SITE_JOBS)
store_mode=${SITE_STORE:-own}
named_bindgen=${SEMIO_TOOL_WASM_BINDGEN:-}; busy_mode=${SITE_BUSY:-refuse}
for variable in ${(k)parameters[(I)(SEMIO|NX|CARGO|VITE|S)_*]}; do unset $variable; done
unset REPO_ROOT
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_UNIT_CACHE_REMOTE=off
cd $live || die "no live checkout"

surface_dir="$copy/🧰️framework/🔨️modules/🗺️surface/🧩️component/📦️packages/🦀️rust"
graph_dir="$copy/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧩️component/📦️packages/🦀️rust"
typeset -A manifest package triple need
manifest=(surface "$surface_dir/Cargo.toml" graph "$graph_dir/Cargo.toml" core "$copy/🌎️hub/Cargo.toml")
package=(surface semio-framework-surface-component graph semio-os-node-graph-component core semio-hub-wfc-component)
triple=(surface wasm32-unknown-unknown graph wasm32-unknown-unknown core wasm32-wasip2)
need=(surface 3 graph 3 deps 1 core 2 site 2)
engines=(surface graph); builds=(surface graph core)
home="$copy/.cache/b/r/m/cargo/home"
cargo=(repo --repo="$copy" cargo --store=shared --configuration=release --)
lanes="$copy/.cache/b/r/m/u/l"
[ $store_mode != live ] || { home="$live/.cache/b/r/m/cargo/home"; cargo=(repo cargo --store=shared --configuration=release --); lanes="$live/.cache/b/r/m/u/l" }

free_gb() { echo $(( $(df -k /System/Volumes/Data | awk 'NR==2{print $4}') * 1024 / 1000000000 )) }
stage_line() { print -r -- "$(date +%H:%M:%S) $1 | free $(free_gb) GB" }
room() {
  local wanted=$(( floor + $2 ))
  [ $(free_gb) -ge $wanted ] && return 0
  [ $dry = on ] && { print -r -- "  would stop: $1 needs $wanted GB free, $(free_gb) GB are"; return 0 }
  die "$1 needs $wanted GB free, $(free_gb) GB are. Can go: $live/.cache/b/r/m/u/l/*/*/build of finished runs, $copy/.cache/b/r/m/u/l/*"
}

watched() {
  python3 -I - "$floor" "$@" <<'PY'
import os, shutil, signal, subprocess, sys, time
floor, out, err, *command = sys.argv[1:]
floor = float(floor)
with open(out, "wb") as stdout, open(err, "wb") as stderr:
    child = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr, start_new_session=True)
    def stop(code, why):
        print(f"  {why}", flush=True)
        for sent in (signal.SIGTERM, signal.SIGKILL):
            try: os.killpg(child.pid, sent)
            except (ProcessLookupError, PermissionError): break
            try: child.wait(timeout=10)
            except subprocess.TimeoutExpired: pass
        sys.exit(code)
    signal.signal(signal.SIGTERM, lambda *_: stop(130, "cancelled"))
    started, said = time.time(), time.time()
    try:
        while child.poll() is None:
            free = shutil.disk_usage("/System/Volumes/Data").free / 1e9
            if free < floor:
                stop(75, f"free disk {free:.1f} GB is below {floor:.0f} GB")
            if time.time() - said >= 60:
                said = time.time()
                with open(err, "rb") as handle:
                    handle.seek(max(0, os.path.getsize(err) - 2000))
                    last = handle.read().decode(errors="replace").replace("\r", "\n").strip().split("\n")[-1:]
                print(f"  {int((said - started) / 60)} min, free {free:.1f} GB | {''.join(last)[:150]}", flush=True)
            time.sleep(5)
    except KeyboardInterrupt:
        stop(130, "cancelled")
    print(f"  took {int(time.time() - started)} s", flush=True)
    sys.exit(child.returncode)
PY
}

fingerprints() {
  python3 -I - "$copy" "$live" <<'PY'
import hashlib, os, re, sys
copy, live = sys.argv[1:]
include = re.compile(rb'include(?:_str|_bytes)?!\s*\(\s*"([^"]+)"')
skip = {".cache", "target", "node_modules", ".git", "dist", "📤️dist"}
def digest_of(tops, seed):
    found = set(seed)
    for top in tops:
        for folder, folders, names in os.walk(f"{copy}/{top}"):
            folders[:] = [f for f in folders if f not in skip and not os.path.islink(os.path.join(folder, f))]
            for name in names:
                if name.endswith((".rs", ".toml", ".wit", "Cargo.lock")):
                    found.add(os.path.join(folder, name))
    digest, extra = hashlib.sha256(), set()
    def add(path):
        with open(path, "rb") as handle:
            data = handle.read()
        digest.update(os.path.relpath(path, copy).encode() + b"\0" + hashlib.sha256(data).digest())
        return data
    for path in sorted(found):
        data = add(path)
        if path.endswith(".rs"):
            extra.update(os.path.normpath(os.path.join(os.path.dirname(path), m.decode(errors="replace"))) for m in include.findall(data))
    for path in sorted(extra - found):
        if os.path.isfile(path):
            add(path)
    return digest.hexdigest()
seed = [f"{copy}/Cargo.toml", f"{copy}/Cargo.lock", f"{live}/.cargo/config.toml", f"{live}/rust-toolchain.toml"]
print(digest_of(["🧰️framework"], seed))
print(digest_of(["🧰️framework", "🌎️hub", "✏️s"], seed))
PY
}

web_fingerprint() {
  python3 -I - "$copy" "$work/artifacts" "$here" <<'PY'
import glob, hashlib, os, sys
copy, artifacts, here = sys.argv[1:]
digest = hashlib.sha256()
for top in ("🧰️framework", "✏️s"):
    for folder, folders, names in os.walk(f"{copy}/{top}"):
        folders[:] = sorted(f for f in folders if f not in {".cache", "target", "node_modules", ".git"} and not os.path.islink(os.path.join(folder, f)))
        for name in sorted(names):
            if name.endswith((".ts", ".tsx", ".mjs", ".js", ".json", ".css", ".html", ".svg")):
                state = os.lstat(os.path.join(folder, name))
                digest.update(f"{folder}/{name}:{state.st_size}:{state.st_mtime_ns}\n".encode())
for path in sorted(glob.glob(f"{artifacts}/*.wasm") + glob.glob(glob.escape(here) + "/site-parts*")):
    with open(path, "rb") as handle:
        digest.update(hashlib.sha256(handle.read()).digest())
print(digest.hexdigest())
PY
}

done_already() { [ $force = off ] && [ -f "$work/stamps/$1" ] && [ "$(<$work/stamps/$1)" = "$2" ] && [ -e "$3" ] }

stage_line "preflight"
busy=$(pgrep -fl '(^|/)cargo (build|check|test|run|clippy|rustc|metadata|fetch|update) |(^|/)rustc |repo (rustc|cargo|run|run-many|affected|test|exec|cache)( |$)')
if [ -n "$busy" ] && [ $busy_mode != allow ]; then
  [ $dry = on ] && print -r -- "  would stop: ${#${(f)busy}} cargo processes are active (SITE_BUSY=allow overrides)" || die "a cargo run is active (SITE_BUSY=allow overrides):\n$(print -r -- "$busy" | cut -c1-160 | head -5)"
fi
for wanted in "$copy/📋️project.json" "$copy/node_modules/vite" "$here/site-parts.sh" "$here/site-sync.sh"; do [ -e "$wanted" ] || die "missing $wanted"; done
node --experimental-wasm-jspi -e 'process.exit(typeof WebAssembly.Suspending === "function" ? 0 : 1)' 2>/dev/null || die "node with JSPI needed"
version=$(awk -F'"' '/^name = "wasm-bindgen"$/{getline; print $2; exit}' "$copy/Cargo.lock")
tool="$base/tools/wasm-bindgen-$version"
bindgen=""
for candidate in "$named_bindgen" "$tool/wasm-bindgen-$version-aarch64-apple-darwin/wasm-bindgen" "$home/bin/wasm-bindgen" ${commands[wasm-bindgen]:-}; do
  [ -x "$candidate" ] && [ "$($candidate --version 2>/dev/null)" = "wasm-bindgen $version" ] && { bindgen=$candidate; break }
done
release=https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$version
archive=wasm-bindgen-$version-aarch64-apple-darwin.tar.gz
if [ -z "$bindgen" ]; then
  if [ $fetch = on ] && [ $dry = off ]; then
    [ "$(uname -sm)" = "Darwin arm64" ] || die "--fetch-bindgen knows Apple silicon only"
    mkdir -p "$tool" && curl -fsSL -o "$tool/$archive" "$release/$archive" && curl -fsSL -o "$tool/$archive.sha256sum" "$release/$archive.sha256sum" || die "download of wasm-bindgen $version failed"
    [ "$(awk '{print $1}' "$tool/$archive.sha256sum")" = "$(shasum -a 256 "$tool/$archive" | awk '{print $1}')" ] || die "checksum of $archive differs"
    tar -xzf "$tool/$archive" -C "$tool" || die "cannot unpack $archive"
    bindgen="$tool/wasm-bindgen-$version-aarch64-apple-darwin/wasm-bindgen"
  elif [ $dry = on ] || [ $prepare = on ] || [ $only != all ]; then
    print -r -- "  the site stage would stop: no wasm-bindgen $version (--fetch-bindgen downloads $release/$archive)"
  else
    die "no wasm-bindgen $version: run with --fetch-bindgen ($release/$archive, 8 MB) or set SEMIO_TOOL_WASM_BINDGEN"
  fi
fi
wasm_opt=($live/.cache/b/t/m/binaryen/*/*/bin/wasm-opt(N)); wasm_opt=$wasm_opt[1]
print -r -- "  wasm-bindgen ${bindgen:-missing}"
print -r -- "  wasm-opt ${wasm_opt:-missing, engines stay unshrunk}"
[ $dry = on ] || mkdir -p "$work/stamps" "$work/artifacts" "$work/site" "$logs" || die "cannot create $work"

stage_line "sync tree2 -> serve2"
if [ "$SITE_SYNC" = off ]; then print -r -- "  off: serve2 stays as it is"
elif [ $dry = on ]; then "$here/site-sync.sh" --dry-run | sed 's/^/  /' | tail -15; else "$here/site-sync.sh" > "$logs/sync.log" || die "sync failed, see $logs/sync.log"; print -r -- "  $(tail -1 "$logs/sync.log")"; fi

stage_line "locks and registry crates"
resolve() { $cargo metadata --locked --offline --format-version=1 --filter-platform $triple[$1] --manifest-path "$manifest[$1]" > /dev/null 2> "$2" }
[ $only = all ] || builds=(core)
[ $only = graph ] && { builds=(graph); engines=(graph) }
for name in $builds; do
  report=$(mktemp) || die "no temporary file"
  if ! resolve $name $report; then
    if [ $dry = on ]; then
      print -r -- "  $name does not resolve: $(grep -a '^error' $report | head -2 | cut -c1-200)"
    else
      if grep -qa 'cannot update the lock file' $report; then
        print -r -- "  $name: repairing the lock offline"
        $cargo update --workspace --offline --manifest-path "$manifest[$name]" > /dev/null 2> $report || die "$name lock: $(grep -a -A3 '^error' $report | head -5)"
      else
        die "$name: crates are missing in $home/registry (repo cargo fetch): $(grep -a -A5 '^error' $report | head -8)"
      fi
      resolve $name $report || die "$name does not resolve (a missing crate needs repo cargo fetch): $(grep -a -A5 '^error' $report | head -8)"
    fi
  fi
  rm -f $report
  print -r -- "  $name checked"
done

typeset -A print_of
if [ $only != deps ]; then
  stage_line "fingerprints"
  prints=(${(f)"$(fingerprints)"}) || die "cannot fingerprint the sources"
  print_of=(surface $prints[1] graph $prints[1] core $prints[2])
fi

changed() {
  local from="$work/stamps/$1.from" info=""
  [ -f "$from" ] && info="${$(<$from)%.wasm}.d"
  python3 -I "$here/site-engine-stale.py" "${info:-none}" "$work/artifacts/$1.wasm" "$work/stamps/$1.sources" "$copy"
}
unchanged() { [ $1 != core ] && [ $force = off ] && [ -z "$(changed $1)" ] }

prune() {
  local lane=${1%%/u/l/*} rest=${1#*/u/l/}
  [ "$1" != "$rest" ] || return 0
  find "$lane/u/l/${rest%%/*}" -type d -name "$2" -prune -exec rm -rf {} + 2>/dev/null
  print -r -- "  removed the $2 intermediates of lane ${rest%%/*}"
}

build() {
  local name=$1 artifact="$work/artifacts/$1.wasm"
  command=($cargo build --offline --manifest-path "$manifest[$name]" -p $package[$name] --target $triple[$name] --profile release --message-format=json-render-diagnostics $parallel)
  if unchanged $name || { [ $name = core ] && done_already $name $print_of[$name] "$artifact" }; then stage_line "$name: skipped, inputs unchanged"; return; fi
  stage_line "$name: build"
  room $name $need[$name]
  if [ $dry = on ]; then print -r -- "  would run: ${(q-)command}"; return; fi
  watched "$logs/$name.jsonl" "$logs/$name.err" $command || die "$name failed ($?):\n$(grep -a -A8 '^error' "$logs/$name.err" | head -40)\nsee $logs/$name.err"
  produced=$(python3 -I - "$logs/$name.jsonl" ${package[$name]//-/_} <<'PY'
import json, sys
log, crate = sys.argv[1:]
found = ""
for line in open(log, encoding="utf-8", errors="replace"):
    if line.startswith("{"):
        row = json.loads(line)
        if row.get("reason") == "compiler-artifact" and row["target"]["name"].replace("-", "_") == crate:
            found = next((f for f in row["filenames"] if f.endswith(".wasm")), found)
print(found)
PY
)
  [ -f "$produced" ] || die "$name: cargo reported no wasm, see $logs/$name.jsonl"
  cp -c "$produced" "$artifact" 2>/dev/null || cp "$produced" "$artifact" || die "$name: cannot keep $produced"
  print -r -- "$produced" > "$work/stamps/$name.from"; print -r -- "$print_of[$name]" > "$work/stamps/$name"
  [ $name = core ] || { rm -f "$work/stamps/$name.sources"; changed $name > /dev/null }
  stage_line "$name: done, $(( $(stat -f %z "$artifact") / 1000000 )) MB"
}

check() {
  command=($cargo check --keep-going --offline --manifest-path "$manifest[$1]" -p $package[$1] --target $triple[$1] --profile release --message-format=json-render-diagnostics $parallel)
  if unchanged $1 || done_already check-$1 $print_of[$1] "$work/stamps/check-$1"; then stage_line "$1: check skipped, inputs unchanged"; return; fi
  stage_line "$1: check"
  room "$1 check" 2
  if [ $dry = on ]; then print -r -- "  would run: ${(q-)command}"; return; fi
  watched "$logs/$1.check.log" "$logs/$1.check.err" $command || die "$1 check failed ($?):\n$(grep -a -A8 '^error' "$logs/$1.check.err" | head -60)\nsee $logs/$1.check.err"
  print -r -- "$print_of[$1]" > "$work/stamps/check-$1"
}

if [ $only = all ]; then
  for name in $engines; do [ $prepare = off ] || check $name; build $name; done
fi
if [ $prepare = on ]; then
  if [ $only != deps ] || ! grep -qs compiler-artifact "$logs/core.check.log"; then rm -f "$work/stamps/check-core"; check core; fi
  stage_line "deps: the core's dependencies that no wfc crate is below"
  if [ $(free_gb) -lt $(( floor + need[deps] )) ]; then stage_line "deps: skipped, $(( floor + need[deps] )) GB free needed"; [ $dry = on ] || exit 1; fi
  front=(${(f)"$($cargo metadata --locked --offline --format-version=1 --filter-platform $triple[core] --manifest-path "$manifest[core]" 2>/dev/null | python3 -I "$here/site-stable-crates.py" ${=SITE_HOLD} --built="$logs/core.check.log")"})
  [ $#front -gt 0 ] || die "no dependency to build ahead"
  command=($cargo build --offline --manifest-path "$manifest[core]" -p${^front} --target $triple[core] --profile release $parallel)
  if [ $dry = on ]; then print -r -- "  would run: ${(q-)command}"
  else watched "$logs/deps.log" "$logs/deps.err" $command || die "deps failed ($?):\n$(grep -a -A8 '^error' "$logs/deps.err" | head -40)\nsee $logs/deps.err"; fi
  if [ $only = deps ] && [ "$SITE_ENGINES" != off ]; then
    for name in $engines; do
      stale=$(changed $name)
      [ -z "$stale" ] && { stage_line "$name: unchanged, kept"; continue }
      print -r -- "  $name sources changed:"; print -r -- "$stale" | head -20 | sed 's/^/    /'
      print_of[$name]=rebuilt; build $name
    done
  fi
  stage_line "prepared; the core is not linked"
  exit 0
fi
if [ $only = all ] && [ $dry = off ] && [ $(free_gb) -lt $(( floor + need[core] )) ]; then
  for name in $engines; do [ -f "$work/stamps/$name.from" ] && prune "$(<$work/stamps/$name.from)" wasm32-unknown-unknown; done
fi
clean_lane() {
  [ $dry = on ] && return 0
  local from="$work/stamps/$1.from"
  [ -f "$from" ] || die "no built $1 to name the release lane"
  local lane=${${"$(<$from)"#*/u/l/}%%/*}
  LANES="$lanes" python3 "$here/lane-roots.py" | python3 -I -c 'import ast, sys
lane = sys.argv[1]
rows = [line for line in sys.stdin if line.startswith(lane + " ")]
foreign = [line.strip() for line in rows if set(ast.literal_eval(line[line.index("{"):])) - {"serve2", "relative-only"}]
sys.exit("no units found" if not rows else "\n".join(foreign) if foreign else 0)' $lane || die "build lane $lane holds units compiled from another source root than serve2 (LANES=$copy/.cache/b/r/m/u/l python3 $here/lane-roots.py $lane): they would be linked as fresh"
  stage_line "lane $lane: only serve2 and relative-only units"
}

if [ $only = graph ]; then
  build graph; clean_lane graph; stage_line "graph engine done"; exit 0
fi
if [ $only = link ]; then
  for name in $engines; do stale=$(changed $name); [ -z "$stale" ] || print -r -- "  $name sources changed since it was built:\n$stale" | head -20; done
fi
clean_lane surface
build core
clean_lane core
if [ $dry = off ]; then
  info="${$(<$work/stamps/core.from)%.wasm}.d"
  python3 -I "$here/site-source-digest.py" "$info" "$copy" "$here/site-release-core-sources.sha256" | sed 's/^/  /' || die "cannot record the linked sources"
fi
[ $only = link ] && { stage_line "linked"; exit 0 }
if [ $dry = off ] && [ $(free_gb) -lt $(( floor + need[site] )) ]; then prune "$(<$work/stamps/core.from)" wasm32-wasip2; fi

web=$(web_fingerprint) || die "cannot fingerprint the web half"
export SITE_SURFACE_WASM="$work/artifacts/surface.wasm" SITE_GRAPH_WASM="$work/artifacts/graph.wasm" SITE_WASM_BINDGEN=$bindgen SITE_WASM_OPT=$wasm_opt SITE_NEED_GB=$(( floor + need[site] ))
command=("$here/site-parts.sh" "$work/artifacts/core.wasm" "$work/site" --release)
if done_already site $web "$work/site/index.html"; then stage_line "site: skipped, inputs unchanged"
else
  stage_line "site: transpile, describe, engines, vite, packing"
  room site $need[site]
  if [ $dry = on ]; then print -r -- "  would run: ${(q-)command}"
  else
    watched "$logs/site.log" "$logs/site.err" $command || die "site failed ($?):\n$(tail -30 "$logs/site.err")\n$(tail -10 "$logs/site.log")"
    print -r -- "$web" > "$work/stamps/site"
    tail -4 "$logs/site.log" | sed 's/^/  /'
  fi
fi
stage_line "$([ $dry = on ] && print 'dry run done, nothing written' || print "done: $work/site")"
