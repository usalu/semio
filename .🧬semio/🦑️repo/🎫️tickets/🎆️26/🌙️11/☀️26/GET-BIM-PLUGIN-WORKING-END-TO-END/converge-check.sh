#!/bin/sh
# Two-job `cargo check --lib` of the live BIM model workspace in one run over all crates (arguments pick groups: 1-schema 2-inferences 3-io 4-editor).
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_STAGE_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off
cd "$(dirname "$0")/../../../../../../.." || exit 1
python3 -I - "$0" "$@" <<'PY'
import os,re,sys,subprocess
root='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model'
out=os.path.join(os.path.dirname(os.path.abspath(sys.argv[1])),'🗑️generated','converge')
os.makedirs(out,exist_ok=True)
text=open(os.path.join(root,'Cargo.toml'),encoding='utf-8').read()
members=re.findall(r'"([^"]+)"',re.search(r'members\s*=\s*\[(.*?)\]',text,re.S).group(1))
groups={'1-schema':[],'2-inferences':[],'3-io':[],'4-editor':[]}
for m in members:
    f=os.path.join(root,m,'Cargo.toml')
    if not os.path.isfile(f): continue
    n=re.search(r'^name\s*=\s*"([^"]+)"',open(f,encoding='utf-8').read(),re.M).group(1)
    if 'tests' in n or '🧪️' in m and 'mut-any' not in n: continue
    g='3-io' if '🚪️io' in m else '4-editor' if '✏️editor' in m or '👁️viewer' in m else '2-inferences' if '💡️inferences' in m else '1-schema' if '🧬️schema' in m or 'formula' in m else '4-editor'
    groups[g].append(n)
picked=[g for g in groups if not sys.argv[2:] or g in sys.argv[2:]]
crates=[p for g in picked for p in groups[g]]
cmd=['repo','cargo','--store=shared','--configuration=prototype','--parallelism=2','--','check','-j','2','--keep-going','--lib','--manifest-path',root+'/Cargo.toml']
for p in crates: cmd+=['-p',p]
with open(os.path.join(out,'check-all.log'),'w') as log:
    r=subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT).returncode
print(len(crates),'crates exit',r,flush=True)
PY
