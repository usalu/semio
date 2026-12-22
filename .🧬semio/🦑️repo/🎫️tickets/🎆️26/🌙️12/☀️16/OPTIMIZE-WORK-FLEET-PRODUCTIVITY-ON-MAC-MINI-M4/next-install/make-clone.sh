#!/bin/bash
# 🧬️ Makes, verifies or runs inside an APFS clone of the live tree: copies the named top-level entries with clonefile (a linked entry as its target), points every link into the live tree at the clone's own copy of that path (or copies the target when the clone has none, also inside read-only folders), refuses any symlink that resolves into the live tree and any cargo target-dir or build-dir that resolves outside the clone, and runs commands with both cargo folders pinned inside the clone while checking that the live .cache gained nothing.
set -u
SRC=${MAKE_CLONE_SRC:-/Users/ueli/Documents/semio}
verify(){ python3 - "$1" "$SRC" "${2:-check}" <<'P'
import os,re,subprocess,sys
root=os.path.realpath(sys.argv[1]);live=os.path.realpath(sys.argv[2]);mode=sys.argv[3];bad=[];tools=[]
inside=lambda t,r:t==r or t.startswith(r+os.sep)
for base,dirs,files in os.walk(root):
    for n in list(dirs)+files:
        p=os.path.join(base,n)
        if not os.path.islink(p):continue
        t=os.path.realpath(p)
        if inside(t,root):continue
        if inside(t,live):
            if mode=='materialize' and os.path.exists(t):
                parent=os.path.dirname(p);mode0=os.stat(parent).st_mode
                if not os.access(parent,os.W_OK):os.chmod(parent,mode0|0o200)
                own=os.path.join(root,os.path.relpath(t,live));os.unlink(p)
                if os.path.lexists(own):os.symlink(own,p)
                else:subprocess.run(['cp','-cRP',t,p],check=True)
                if mode0!=os.stat(parent).st_mode:os.chmod(parent,mode0)
                continue
            bad.append((p[len(root)+1:],t))
        else:tools.append((p[len(root)+1:],t))
cache=os.path.join(root,'.cache')
if os.path.islink(cache):bad.append(('.cache',os.path.realpath(cache)))
cfg=os.path.join(root,'.cargo','config.toml')
if os.path.exists(cfg):
    for k,v in re.findall(r'^\s*(target-dir|build-dir)\s*=\s*"([^"]+)"',open(cfg).read(),re.M):
        t=os.path.realpath(os.path.join(root,v))
        if not inside(t,root):bad.append(('.cargo/config.toml '+k,t))
for p,t in bad[:30]:print('POINTS INTO THE LIVE TREE OR OUTSIDE THE CLONE',p,'->',t)
for p,t in tools[:10]:print('toolchain link (allowed)',p,'->',t)
print('links or cargo folders outside the clone:',len(bad),'| toolchain links outside it:',len(tools));sys.exit(1 if bad else 0)
P
}
cargo_dir(){ python3 - "$1" "$2" <<'P'
import os,re,sys
root,key=sys.argv[1],sys.argv[2];cfg=os.path.join(root,'.cargo','config.toml')
m=re.search(r'^\s*'+key+r'\s*=\s*"([^"]+)"',open(cfg).read(),re.M) if os.path.exists(cfg) else None
print(os.path.join(os.path.realpath(root),m.group(1) if m else '.cache/clone-cargo/'+key))
P
}
case "${1:-}" in
--verify) verify "$2"; exit $?;;
--materialize) verify "$2" materialize; verify "$2"; exit $?;;
--run)
  DST=$2; shift 2; verify "$DST" >/dev/null || { verify "$DST"; echo "refused: the clone is not sealed off"; exit 3; }
  stamp=$(mktemp); mkdir -p "$SRC/.cache"
  ( cd "$DST" && CARGO_TARGET_DIR=$(cargo_dir "$DST" target-dir) CARGO_BUILD_BUILD_DIR=$(cargo_dir "$DST" build-dir) "$@" ); rc=$?
  leaked=$(find "$SRC/.cache" -maxdepth 6 -newer "$stamp" -path "*/.cache/b/*" 2>/dev/null | head -5); rm -f "$stamp"
  [ -n "$leaked" ] && { echo "note: the live .cache/b changed during the run (other builds on this machine write there too; the cargo folders of this run were pinned inside the clone):"; echo "$leaked"; }
  exit $rc;;
esac
DST=$1; shift
[ -e "$DST" ] && { echo "refused: $DST exists"; exit 2; }
mkdir -p "$DST"
for e in "$@"; do if [ -L "$SRC/$e" ]; then cp -cRP "$(python3 -c 'import os,sys;print(os.path.realpath(sys.argv[1]))' "$SRC/$e")" "$DST/$e" || exit 1; else cp -cRP "$SRC/$e" "$DST/" || exit 1; fi; done
verify "$DST" materialize; verify "$DST" || { echo "refused: the clone holds links or cargo folders that point outside it; removing it"; chmod -R u+w "$DST"; rm -rf "$DST"; exit 3; }
echo "clone ok: $DST"
