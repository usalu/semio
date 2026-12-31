#!/bin/zsh
# usage: stage-release.sh <stage> <new scratch folder>; through hub-slot.py. Builds the program `repo` of a STAGE for release in the stage's overlay (next-binary-run.sh: sandboxed, disk and beat limits), copies it to <folder>/repo with its sha256 and the checksum of the stage tree, then runs that program's own self-check with writes allowed only in the folder and without IP network. Installs, publishes, approves and seals nothing; says CHANGED if store, entry or installed versions differ afterwards.
set -u; STAGE=$1 OUT=${2:A} T=${0:A:h}; S=$HOME/.local/share/semio/$STAGE; [[ -e $OUT || $OUT == /Users/Shared/* || $OUT == /Users/*/Documents/* ]] && { echo "refused: a new folder away from the store and the repository"; exit 2; }
mkdir -p $OUT/tmp; export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
sum() { (cd $S/tree && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 shasum -a 256 | shasum -a 256 | cut -c1-16); }
state() { { ls -laT /Users/Shared/semio-store/v1/native/*/ "$HOME/Library/Application Support/semio/fleet/entry/native" "$HOME/.local/share/semio/repo/g"; ls /Users/Shared/semio-store/v1/native/*/*/; } 2>/dev/null | grep -v -e '\.lock' -e ' \.\.$' | shasum -a 256; }
first=$(sum) before=$(state); echo "stage tree $first, $(date +%T)" | tee $OUT/stage.sum
QUICK=1 zsh $T/next-binary-run.sh $OUT/build.log repo stage cargo $S --store=shared --configuration=release -- build --locked --message-format=json-render-diagnostics -p semio-framework-repo-cli --bin repo; code=$?; echo "build exit $code"; (( code )) && exit $code
file=$(python3 -I -c 'import json,sys
out=""
for l in open(sys.argv[1],encoding="utf8",errors="replace"):
    if "\"compiler-artifact\"" in l:
        r=json.loads(l[l.index("{"):])
        if r.get("executable") and r["target"]["name"]=="repo":out=r["executable"]
print(out)' $OUT/build.log)
[[ -f $file ]] || { echo "no program named in the build log"; exit 1; }
cp $file $OUT/repo && shasum -a 256 $OUT/repo; [[ $(sum) == $first ]] || { echo "the stage changed during the build"; exit 1; }
HOME=$OUT/tmp TMPDIR=$OUT/tmp sandbox-exec -p "(version 1)(allow default)(deny file-write*)(allow file-write* (subpath \"$OUT\") (literal \"/dev/null\") (subpath \"/dev/fd\"))(deny process-exec (literal \"/bin/launchctl\"))(deny signal)(allow signal (target same-sandbox))(deny network* (remote ip))(deny network* (local ip))" $OUT/repo replica self-check --boot-seconds 60 | tee $OUT/self-check.json; code=${pipestatus[1]}; echo "self-check exit $code"
[[ $before == $(state) ]] && echo "store, entry and installed versions unchanged" || { echo "CHANGED: store, entry or installed versions"; code=1; }
exit $code
