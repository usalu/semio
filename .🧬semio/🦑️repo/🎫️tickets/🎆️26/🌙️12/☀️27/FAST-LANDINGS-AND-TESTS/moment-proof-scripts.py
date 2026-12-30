"""🕰️ Writes the hub scripts that prove `promotion-survives-an-edit-stage` on live's text of now: 1 its own two tests with the stage, 2 the one red law on live, 3 the main test of the start code in seven parts with the stage, 4 and 5 every other test of the sealed tools that touches what it changes. Usage: python3 -I moment-proof-scripts.py. Run again after every landing."""
import json,os,re,shutil,subprocess,sys
D=os.path.dirname(os.path.abspath(__file__));H=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';S='promotion-survives-an-edit-stage';X='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed'
own=[X+'/🧪️tests/🕰️survives-an-edit/🟦️.ts',X+'/🕰️moment/🧪️tests/🟦️.ts']
parts=D+'/🗑️generated/moment-parts.txt';subprocess.run([sys.executable,'-I',D+'/split-start-test.py','5',parts,S],check=True,stdout=subprocess.DEVNULL)
N=H+'moment-red-on-live-CHECK-ONLY-stage/';shutil.rmtree(N,ignore_errors=True);os.makedirs(os.path.dirname(N+'tree/'+own[0]));os.makedirs(N+'base');shutil.copyfile(H+S+'/tree/'+own[0],N+'tree/'+own[0])
json.dump({'version':1,'id':'moment-red-on-live-CHECK-ONLY-stage','lane':'agent','title':'Check only, never land: the law of the moment on live','after':[],'bases':{own[0]:None},'deletes':[]},open(N+'stage.json','w'),ensure_ascii=False,indent=2)
key=re.compile(r'📤️promotion/🟦️|🔁️promoter/🟦️|🚦️trampoline/🟦️|✅️verification/🏃️promote');others=[]
for d,_,fs in os.walk(R+X):
    if '🧪️tests' not in d:continue
    for f in sorted(fs):
        p=os.path.relpath(d+'/'+f,R)
        if f.endswith('.ts') and p!=X+'/🧪️tests/🚦️trampoline/🟦️.ts':
            s=open(d+'/'+f,encoding='utf8').read()
            if key.search(s) and re.search(r'\b(test|it)\(',s):others.append(p)
J='moment-and-session-CHECK-ONLY-stage';subprocess.run([sys.executable,'-I',D+'/join-stages.py',J,S,'moment-read-past-session-check-stage'],check=True,stdout=subprocess.DEVNULL);past=[q for q in json.load(open(H+'moment-read-past-session-check-stage/stage.json'))['bases'] if '🧪️' in q and q.endswith('.ts')]
others.sort();half=len(others)//2;runs=[(J,own+past),('moment-red-on-live-CHECK-ONLY-stage',own[:1]),('check-start-cases-REPAIR-stage',open(parts,encoding='utf8').read().split('\n')),(S,others[:half]),(S,others[half:])]
for i,(stage,files) in enumerate(runs,1):
    p=f'{D}/🗑️generated/moment-{i}.sh'
    open(p,'w',encoding='utf8').write(f'''#!/bin/sh
# 🕰️ Proof {i} of 5 for {S}: {len(files)} files on {stage}.
export SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_REAL_LAUNCHD_TESTS=0; unset SEMIO_CAS_ROOT
cd {R} || exit 1
python3 -I "{D}/../EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" {stage} timeout --signal=TERM 2700 repo stage test "{H}{stage}" --language=en -- {" ".join('"'+f+'"' for f in files if f)}
r=$?; echo "moment-{i}.sh exit $r $(date +%H:%M:%S)"; exit $r
''')
    c=subprocess.run([sys.executable,'-I',D+'/check-banned.py',p],capture_output=True,text=True);print(i,stage,len(files),'files | banned check exit',c.returncode,(c.stdout+c.stderr).strip().split('\n')[-1][:150])
