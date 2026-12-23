#!/bin/sh
# Real replica daemon writes held conflict rows while a second writer appends to the same log. usage: sh change-groups-torn-real.sh <scratch> <overlay> <bun> [files]
set -e
S=$1; O=$2; B=$3; N=${4:-600}; HERE=$(cd "$(dirname "$0")" && pwd)
V=001797831175781-fb1d489bee6b1ff4
rm -rf "$S"; mkdir -p "$S/home" "$S/a" "$S/b" "$S/store/v1/native/darwin-aarch64"
cp -R "/Users/Shared/semio-store/v1/native/darwin-aarch64/$V" "$S/store/v1/native/darwin-aarch64/"
BIN="$S/store/v1/native/darwin-aarch64/$V/repo"
python3 -I - "$S" "$BIN" <<'P'
import json,hashlib,os,sys
S,p=sys.argv[1:];b=open(p,'rb').read();d=hashlib.sha256(b'scratch').hexdigest();root=f'{S}/store/v1/bootstrap/code/{d}'
os.makedirs(f'{root}/files/bin',exist_ok=True);open(f'{root}/files/bin/repo-darwin-aarch64','wb').write(b)
json.dump({"createdMs":1,"digest":d,"moduleRoot":"m","version":1,"files":[{"bytes":len(b),"executable":True,"path":"bin/repo-darwin-aarch64","sha256":hashlib.sha256(b).hexdigest()}]},open(f'{root}/sealed.json','w'))
P
run(){ env -i HOME="$S/home" PATH=/usr/bin:/bin TMPDIR="$S" "$BIN" --language=en replica "$@"; }
for t in a b; do (cd "$S/$t" && git init -q . && printf '.cache/\n' > .gitignore && echo seed > seed.txt && git add -A && git -c user.name=t -c user.email=t@t -c commit.gpgsign=false -c core.hooksPath=/dev/null commit -qm seed); done
run seed --group g1 --origin scratch-a --store "$S/store" --worktree "$S/a" >/dev/null 2>&1; run join --group g1 --origin scratch-b --store "$S/store" --worktree "$S/b" >/dev/null 2>&1
start(){ (cd "$S" && exec env -i HOME="$S/home" PATH=/usr/bin:/bin TMPDIR="$S" "$BIN" --language=en replica run --worktree "$S/$1" --store "$S/store" >"$S/$1.log" 2>&1) & echo $! > "$S/$1.pid"; }
trap 'kill $(cat "$S/a.pid") $(cat "$S/b.pid") 2>/dev/null || true' EXIT
start a; start b; sleep 6
python3 -I -c "import sys;[open(f'{sys.argv[1]}/a/f{i}.txt','w').write('base\n') for i in range(int(sys.argv[2]))]" "$S" "$N"
i=0; while [ "$(ls "$S/b" | grep -c '^f')" -lt "$N" ]; do sleep 1; i=$((i+1)); [ $i -lt 120 ]; done
sleep 5; mkdir -p "$S/b/.cache/f/conflicts"; : > "$S/b/.cache/f/conflicts/hold"
kill $(cat "$S/b.pid"); sleep 3
python3 -I -c "import sys;[open(f'{sys.argv[1]}/a/f{i}.txt','w').write('theirs\n') for i in range(int(sys.argv[2]))]" "$S" "$N"; sleep 15
python3 -I -c "import sys;[open(f'{sys.argv[1]}/b/f{i}.txt','w').write('mine\n') for i in range(int(sys.argv[2]))]" "$S" "$N"
"$B" "$HERE/change-groups-torn-real.ts" "$O" "$S/b" "$N" & H=$!
start b; wait $H
