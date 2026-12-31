#!/bin/bash
# reports-do-not-wait-for-code-stage: Rust compile and tests in a private clone of the framework with a scratch target and HOME, never the installed target. usage: <setup|red|green [cargo test args…]>
set -u
LIVE=/Users/ueli/Documents/semio
S=$HOME/.local/share/semio/reports-do-not-wait-for-code-stage
W=$HOME/.local/share/semio/scratch-late-reports-target
M='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree'
free() { df -g "$HOME" | awk 'NR==2{print $4}'; }
# only the framework is copied and some of its members need crates that lie outside: the scratch manifest names the crates under test alone (cargo takes their path dependencies in by itself)
members() { python3 -I - "$W/tree" "$M/🔁️replica/🛟️supervisor" "$M/🔁️replica/🏃️daemon" "$M/🩺️attest" <<'PY'
import re,sys
path=sys.argv[1]+'/Cargo.toml';text=open(path,encoding='utf-8').read()
listed=''.join(f'  "{crate}/📦️packages/🦀️rust",\n' for crate in sys.argv[2:])
open(path,'w',encoding='utf-8').write(re.sub(r'(?ms)^members = \[\n.*?^\]',lambda _:'members = [\n'+listed+']',text,count=1))
PY
}
# the registry of this account holds unpacked sources without their archives: a directory source of links serves them offline
vendor() { python3 -I - "$HOME/.cargo/registry/src" "$W" <<'PY'
import glob,json,os,re,sys
source,w=sys.argv[1:3];unpacked={os.path.basename(path):path for path in glob.glob(source+'/*/*')}
for block in open(w+'/tree/Cargo.lock',encoding='utf-8').read().split('[[package]]')[1:]:
    fields=dict(re.findall(r'(?m)^(name|version|checksum) = "([^"]+)"',block));key=fields.get('name','')+'-'+fields.get('version','')
    if 'checksum' not in fields or key not in unpacked: continue
    target=w+'/vendor/'+key;os.makedirs(target,exist_ok=True)
    for name in os.listdir(unpacked[key]):
        if name!='.cargo-checksum.json' and not os.path.lexists(target+'/'+name): os.symlink(unpacked[key]+'/'+name,target+'/'+name)
    open(target+'/.cargo-checksum.json','w').write(json.dumps({'files':{},'package':fields['checksum']}))
os.makedirs(w+'/cargo-home',exist_ok=True)
open(w+'/cargo-home/config.toml','w').write('[source.crates-io]\nreplace-with = "unpacked"\n[source.unpacked]\ndirectory = "'+w+'/vendor"\n')
PY
}
overlay() { (cd "$S/tree" && find . -type f) | while read -r f; do mkdir -p "$W/tree/$(dirname "$f")"; cp "$S/tree/$f" "$W/tree/$f"; touch "$W/tree/$f"; done; members; vendor; }
run() {
  [ "$(free)" -ge 35 ] || { echo "disk too full: $(free) GiB"; return 75; }
  (cd "$W/tree" && exec env -i PATH="$HOME/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin" HOME="$W/home" TMPDIR="$W/tmp" CARGO_HOME="$W/cargo-home" RUSTUP_HOME="$HOME/.rustup" \
    CARGO_TARGET_DIR="$W/target" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 RUST_MIN_STACK=67108864 SEMIO_BUILD_MODE=prototype \
    sandbox-exec -p '(version 1)(allow default)(deny file-write* (subpath "/Users/Shared/semio-store") (subpath "/Users/ueli/Documents/semio"))' nice -n 10 cargo test --offline -j 6 "$@") &
  local job=$!
  while kill -0 $job 2>/dev/null; do [ "$(free)" -ge 35 ] || { echo "stopping own cargo: disk $(free) GiB"; pkill -TERM -P $job; kill -TERM $job; }; sleep 10; done
  wait $job
}
case $1 in
  setup)
    mkdir -p "$W/tree" "$W/home" "$W/tmp"
    cp "$LIVE/Cargo.toml" "$LIVE/Cargo.lock" "$LIVE/rust-toolchain.toml" "$W/tree/"
echo "REFUSED: this step cloned a whole folder, which stops every write on the hub; lay the copy with gentle-copy.py file by file" >&2; exit 78 # was: cp -cR "$LIVE/🧰️framework" "$W/tree/"; echo "clone exit $? free $(free) GiB" ;;
  red)
    overlay
    cp "$LIVE/$M/🩺️attest/🩺️attester/🦀️.rs" "$W/tree/$M/🩺️attest/🩺️attester/🦀️.rs"
    run -p semio-framework-attest --lib the_report_that_is_due; a=$?
    C="$M/🔁️replica/🛟️supervisor"
    cp "$LIVE/$C/🔏️code/🦀️.rs" "$W/tree/$C/🔏️code/🦀️.rs"; cp "$LIVE/$C/🦀️.rs" "$W/tree/$C/🦀️.rs"
    python3 -I - "$LIVE/$C/🧪️tests/🦀️.rs" "$S/tree/$C/🧪️tests/🦀️.rs" "$W/tree/$C/🧪️tests/🦀️.rs" <<'PY'
import sys
live,staged,out=(open(p,encoding='utf-8') if i<2 else p for i,p in enumerate(sys.argv[1:]))
new=staged.read(); new=new[new.index('fn walk()'):]
helpers=new[:new.index('#[test]')]
leftover=new[new.index('#[cfg(unix)]\n#[test]\nfn a_prune_finishes'):new.index('#[cfg(unix)]\n#[test]\nfn a_deletion')]
open(out,'w',encoding='utf-8').write(live.read()+'\n'+helpers+leftover)
PY
    run -p semio-framework-replica-supervisor --lib a_prune_finishes; b=$?
    echo "red: attest exit $a, supervisor exit $b (both expected to fail)"; overlay ;;
  green)
    shift; overlay; run "$@"; a=$?; echo "green exit $a free $(free) GiB"; exit $a ;;
esac
