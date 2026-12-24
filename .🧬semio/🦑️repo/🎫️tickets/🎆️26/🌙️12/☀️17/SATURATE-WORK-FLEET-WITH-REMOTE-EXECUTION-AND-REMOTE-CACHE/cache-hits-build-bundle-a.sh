#!/bin/sh
# 📦️ Builds cache-hits/stage-bundle-a from the authors' stages, restores the home argument at the two snapshot calls and quick-checks it. Run from the checkout root.
set -e
T="$(cd "$(dirname "$0")" && pwd)"; C="$HOME/.local/share/semio"; W="$C/cache-hits"
rm -rf "$W/change-groups-trimmed" "$W/stage-bundle-a"
cp -R "$C/change-groups-stage" "$W/change-groups-trimmed"
rm "$W/change-groups-trimmed/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️missing-half/🟦️.ts"
python3 -I "$T/cache-hits-merge-stages.py" "$W/stage-bundle-a" "$C/held-puts-publication-stage" "$C/held-stage-probe-stage" "$C/promotion-cause-stage" "$C/missing-half-guard-stage" "$W/change-groups-trimmed" "$C/cache-memory-bound-stage" "$C/disk-stage/fsmonitor-bound" "$C/disk-stage/fsmonitor-tests" "$C/disk-stage/snapshot-base-home" | tail -1
python3 -I - <<'P'
import json,hashlib,os
S=os.path.expanduser('~/.local/share/semio/cache-hits/stage-bundle-a')
d=json.load(open(S+'/stage.json'))
R='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery'
for p,old,new in [(R+'/🔌️real/🟦️.ts','context.workspace,context.environment);};','context.workspace,context.environment,undefined,context.home);};'),(R+'/🧪️tests/🟦️.ts','base=await snapshotBaseV1(root,environment),at=Date.now()','base=await snapshotBaseV1(root,environment,undefined,root),at=Date.now()')]:
    assert p not in d['bases'],p
    live=open(p,'rb').read();s=live.decode();assert s.count(old)==1,(p,s.count(old))
    d['bases'][p]=hashlib.sha256(live).hexdigest()
    for side,v in (('tree',s.replace(old,new).encode()),('base',live)):
        os.makedirs(os.path.dirname(S+'/'+side+'/'+p),exist_ok=True);open(S+'/'+side+'/'+p,'wb').write(v)
json.dump(d,open(S+'/stage.json','w'),ensure_ascii=False,indent=1)
print('files',sum(len(f) for _,_,f in os.walk(S+'/tree')))
P
bun="$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/90987a3a*/bun)"
"$bun" "$T/offload-saturation-quick-check.ts" "$W/stage-bundle-a" | tail -8 | cut -c1-400
