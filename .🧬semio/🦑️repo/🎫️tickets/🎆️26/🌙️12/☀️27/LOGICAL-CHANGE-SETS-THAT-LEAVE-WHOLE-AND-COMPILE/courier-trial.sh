#!/bin/zsh
# usage: repo capacity run --memory=1024 -- zsh courier-trial.sh <native program> <new scratch folder> [<courier stage> [<cases, e.g. b,c>]]
# Lays the courier stage over a copy of shared-worktree below the scratch folder, then runs courier-trial.ts in the sandbox of base-trial.sh, after base-trial.py has proved that sandbox.
set -u; (( $# >= 2 )) || { sed -n 2p $0; exit 2; }
BINARY=${1:A} S=${2:A} T=${0:A:h} STAGE=${3:-$HOME/.local/share/semio/set-courier-3-stage} ROOT=/Users/ueli/Documents/semio
[[ $S == /Users/Shared/* || $S == /Users/*/Documents/* || $S == /Users/*/Library/* || -e $S ]] && { echo "refused: the scratch folder must be a new folder away from the store, the repository and Library"; exit 2; }
mkdir -p "$S/overlay"; cd $ROOT || exit 2
W="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
python3 -I - "$S/overlay" "$STAGE/tree" "$W" <<'P'
import os,sys
O,U,W=sys.argv[1:];R=os.getcwd();F=[os.path.relpath(os.path.join(d,n),U) for d,_,f in os.walk(U) for n in f];D={"",os.path.dirname(W)}
for f in F+[W+"/x"]:
  p=f.split("/")
  for i in range(1,len(p)):
    q="/".join(p[:i])
    if q!=W and not q.startswith(W+"/"):D.add(q)
for d in sorted(D,key=len):
  os.makedirs(O+"/"+d,exist_ok=True)
  if os.path.isdir(R+"/"+d):
    for n in os.listdir(R+"/"+d):
      r=(d+"/"+n).lstrip("/")
      if r!=W and r not in D and r not in F and not(d=="" and n.startswith(".")) and not os.path.lexists(O+"/"+r):os.symlink(R+"/"+r,O+"/"+r)
P
cp -cR "$W" "$S/overlay/$W"; (cd "$STAGE/tree" && find . -type f | while read -r f; do mkdir -p "$S/overlay/$(dirname "$f")"; cp "$f" "$S/overlay/$f"; done)
BUN=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
PROFILE="(version 1)(allow default)(deny file-write*)(allow file-write* (subpath \"$S\") (literal \"/dev/null\") (literal \"/dev/tty\") (subpath \"/dev/fd\"))(deny process-exec (literal \"/bin/launchctl\"))(deny signal)(allow signal (target same-sandbox))(deny network* (remote ip))(deny network* (local ip))"
sandbox-exec -p "$PROFILE" python3 -I -u "$T/base-trial.py" "$BINARY" "$S" --expect=today --preflight-only || exit 3
now=$(date +%H%M); (( 10#$now >= 18 && 10#$now < 50 )) && { echo "not between 00:18 and 00:50"; exit 2; }
exec nice -n 10 sandbox-exec -p "$PROFILE" env HOME="$S/home" TMPDIR="$S" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en $BUN "$T/courier-trial.ts" "$BINARY" "$S" ${4:-}
