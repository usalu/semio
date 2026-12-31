#!/bin/sh
# 🧪️ Trial: the same two test files of finished stages (one green, one red) on one worker past its mark, then on the hub's light line; compares verdict, counts and failing names. Run on the hub.
#   sh trial-stage-test-on-a-worker.sh [--dry-run | --send] [--on g1-mNN] [--green <stage> <file>] [--red <stage> <file>]   (default: --dry-run, g1-m17)
# --dry-run reads and prints; it sends no job, lifts no mark and writes nothing. --send needs the coordinating session's word for the machine mark and the class mark.
# It refuses unless `lent-work-runs-behind-the-machines-own` is live, the machine's job service runs the hub's text, both stages still stand on live, and the class `test-file` is held.
# Exit: 0 both agree and are as expected, 1 they differ, 2 usage, 3 refused or not started, 5 a run gave no verdict (nothing further is sent).
R="$HOME/Documents/semio"; D="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27"; T="$D/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE"
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'
GS=bundle-3-stage; GF="$B/🌐️remote-execution/🛰️sidecar/🚦️ready/🧮️plan-funding/🧪️tests/🟦️.ts"
RS=a-foreign-owner-stop-first-stage; RF="$B/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🛑️too-heavy/🟦️.ts"
mode=dry; on=g1-m17
while [ $# -gt 0 ]; do case "$1" in --dry-run) mode=dry;; --send) mode=send;; --on) on="$2"; shift;; --green) GS="$2"; GF="$3"; shift 2;; --red) RS="$2"; RF="$3"; shift 2;; *) sed -n '2,7p' "$0"; exit 2;; esac; shift; done
case "$on" in g1-m[0-9][0-9]) ;; *) echo "no worker: $on"; exit 2;; esac
LIGHT="$D/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/parallel-stage-test.sh"
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$R" || exit 3
[ -f .cache/f/sidecars/build-scheduler.drain.json ] || { echo "not the hub: no drain marks here"; exit 3; }
export SEMIO_REPO_SELF_REINSTALL=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 PYTHONDONTWRITEBYTECODE=1; unset SEMIO_CAS_ROOT

python3 -I - "$on" "$GS" "$GF" "$RS" "$RF" <<'P'
import hashlib,importlib.util,json,os,sys,time
sys.dont_write_bytecode=True
on,*pairs=sys.argv[1:];H=os.path.expanduser('~/.local/share/semio/');no=[]
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/';W=B+'🌐️remote-execution/👷️worker/🟦️.ts'
def read(p):
    try:return open(p,encoding='utf8').read()
    except OSError:return None
live=read(W);staged=read(H+'lent-work-runs-behind-the-machines-own-stage/tree/'+W)
need=[l.strip() for l in staged.split('\n') if 'lowerLentWorkV1' in l] if staged else []
if not need:need=['const lowerLentWorkV1','(run.lower??lowerLentWorkV1)(pid)']
missing=sum(n not in live for n in need)
if missing:no.append(f'lent-work-runs-behind-the-machines-own is not live ({missing} of {len(need)} lines with lowerLentWorkV1 are not in live\'s worker file)')
def agent(o):
    try:return json.load(open(f'/Users/Shared/semio-store/v1/origins/{o}/sidecar-code.json'))['roles']['agent']
    except (OSError,ValueError,KeyError):return {}
hub,there=agent('g1-server'),agent(on)
if not hub or there.get('running')!=hub.get('disk'):no.append(f"the job service of {on} runs {there.get('running')}, the hub's text is {hub.get('disk')}")
for stage,path in zip(pairs[::2],pairs[1::2]):
    try:bases=json.load(open(H+stage+'/stage.json'))['bases']
    except (OSError,ValueError):no.append('no such stage: '+stage);continue
    now=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None
    stale=[p for p,b in bases.items() if now(p)!=b]
    if all(now(H+stage+'/tree/'+p)==b for p,b in bases.items()):no.append(stage+': carries no change to live')
    if stale:no.append(f'{stage}: {len(stale)} bases no longer equal live (landed or overtaken), pick another pair')
    if not (os.path.isfile(H+stage+'/tree/'+path) or os.path.isfile(path)):no.append('no such test file: '+path)
s=importlib.util.spec_from_file_location('c','.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/check-banned.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
rows=m.banned_rows(open('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/banned-tests.md',encoding='utf8').read())
banned=m.real_paths(rows,pairs[1::2])[0]
if len(rows)<14 or any(f in banned for f in pairs[1::2]):no.append('a file is on the list of banned tests, or the list is not whole')
marks={r['origin']:r for r in json.load(open('.cache/f/sidecars/build-scheduler.drain.json'))['rows'] if r['untilMs']>time.time()*1000}
if 'class.test-file' not in marks:no.append('the class test-file is not held: one-job-past-a-mark.py --class= has nothing to open')
if f'open.test-file.{on}' in marks:no.append(f'the class is already open on {on}')
print(f"machine {on} | mark: {marks.get(on,{}).get('reason','none')}")
try:
    base=f'/Users/Shared/semio-store/v1/origins/{on}/';h=json.load(open(base+'host.json'));w=json.load(open(base+'waiters.json'))
    print(f"machine {on} | disk {h['disk']['freeBytes']/2**30:.1f} GiB (start from 30) | grantable {w['grantableMegabytes']} MB (start from 3000) | waiting {w['count']}")
except (OSError,ValueError,KeyError) as e:print('records of the machine unread:',e)
for n in no:print('REFUSED:',n)
sys.exit(3 if no else 0)
P
checked=$?

work=$(mktemp -d "${TMPDIR:-/tmp}/trial-stage.XXXXXX") || exit 3
trap 'rm -f "$work/run.ts"; rmdir "$work"' EXIT
cat > "$work/run.ts" <<'TS'
import {writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";
const [mode,stage,file,worker,out]=process.argv.slice(2),R=join(homedir(),"Documents/semio"),B=join(R,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const [{landChangesetV1},{landFailedTestNamesV1},{offloadCheckoutTestV1,checkoutTestMemoRootV1},{stagedTextDigestV1},budgets]=await Promise.all([import(join(B,"🚉️land/🟦️.ts")),import(join(B,"🚉️land/🔬️gates/🟦️.ts")),import(join(B,"🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts")),import(join(B,"🌐️remote-execution/🚀️offload/🔬️checkout-test/🧾️text/🟦️.ts")),import(join(R,"🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🟦️.ts"))]);
const set=landChangesetV1(join(homedir(),".local/share/semio",stage!)),need=budgets.testFileNeedMegabytesV1(budgets.readTestFileBudgetsV1(),[file]);
const entries=set.entries.map((row:{path:string;op:string;base?:string;after?:string})=>({path:row.path,op:row.op,...row.base?{base:row.base}:{},...row.after?{after:row.after}:{}})),bytes=new Map<string,Uint8Array>();
for(const row of set.entries)if(row.after&&set.bytes.has(row.path))bytes.set(row.after,set.bytes.get(row.path)!);
console.log(`stage ${stage}: ${entries.length} files, text ${stagedTextDigestV1(set.entries).slice(0,12)}, need ${need??"by class"} MB`);
if(mode==="plan")process.exit(0);
const stop=new AbortController();for(const name of ["SIGINT","SIGTERM","SIGHUP"] as const)process.once(name,()=>stop.abort());
let output="";const began=Date.now();
const done=await offloadCheckoutTestV1({root:R,memoRoot:checkoutTestMemoRootV1(R),environment:{...process.env,SEMIO_WORKSPACE_ROOT:R},file:file!,target:{platform:"darwin-arm64",worker:worker!},overlay:{value:{entries,gate:{kind:"tests",paths:[file!]}},bytes},...need===undefined?{}:{needMegabytes:need},budgetSeconds:300,retryMilliseconds:0,language:"en",signal:AbortSignal.any([stop.signal,AbortSignal.timeout(900_000)]),onStage:(name:string)=>console.log(`${new Date().toISOString()} ${name}`),onOutput:(text:string)=>{output+=text;}});
if(done.kind!=="done"){console.log("NO VERDICT "+JSON.stringify(done).slice(0,1500));process.exit(6);}
const row=(done.result as {files?:readonly {file:string;status:string;pass?:number;fail?:number;skip?:number;error?:string;tail?:string;notRun?:string}[]}).files?.find(item=>item.file===file);
if(row===undefined||row.notRun!==undefined){console.log("NO VERDICT "+JSON.stringify(row??done.result).slice(0,1500));process.exit(6);}
writeFileSync(out!,JSON.stringify({where:done.origin,passed:row.status==="passed"&&done.exitCode===0,pass:row.pass??0,fail:row.fail??0,skip:row.skip??0,names:landFailedTestNamesV1([row.error??"",row.tail??"",done.stderr,output].join("\n")),seconds:Math.round((Date.now()-began)/1000)},null,1));
process.exit(0);
TS

if [ "$mode" = dry ]; then
  "$BUN" "$work/run.ts" plan "$GS" "$GF" "$on" - || echo "REFUSED: the requester cannot load"
  "$BUN" "$work/run.ts" plan "$RS" "$RF" "$on" - || echo "REFUSED: the requester cannot load"
  for pair in "$GS $GF" "$RS $RF"; do echo "would send: start-when-free.py $on 3000 20 -- one-job-past-a-mark.py $on <log> --class=test-file --disk=30 -- bun run.ts send ${pair%% *} '${pair#* }' $on <json>"; done
  echo "would then run: sh parallel-stage-test.sh $GS '$GF' ; sh parallel-stage-test.sh $RS '$RF'"
  [ "$checked" -eq 0 ] && echo "DRY RUN: ready to send" || echo "DRY RUN: --send would refuse"; exit "$checked"
fi
[ "$checked" -eq 0 ] || exit 3
G="$T/🗑️generated/trial-stage-on-worker/$(date +%m%d-%H%M%S)"; mkdir -p "$G" || exit 3
for c in green red; do
  if [ $c = green ]; then s=$GS; f=$GF; else s=$RS; f=$RF; fi
  SYNC_STARTED=$(python3 -I -c 'import json,sys;print(json.load(open(f"/Users/Shared/semio-store/v1/origins/{sys.argv[1]}/activity.json"))["startedMs"])' "$on") || exit 3; export SYNC_STARTED
  python3 -I "$T/start-when-free.py" "$on" 3000 20 -- python3 -I "$T/one-job-past-a-mark.py" "$on" "$G/worker-$c.log" --class=test-file --disk=30 -- "$BUN" "$work/run.ts" send "$s" "$f" "$on" "$G/worker-$c.json"
  code=$?; cat "$G/worker-$c.log.out" 2>/dev/null
  [ -s "$G/worker-$c.json" ] || { echo "no verdict from $on for the $c file (exit $code), nothing further is sent; logs in $G"; [ "$code" -eq 3 ] && exit 3; exit 5; }
done
for c in green red; do
  if [ $c = green ]; then s=$GS; f=$GF; else s=$RS; f=$RF; fi
  sh "$LIGHT" "$s" "$f" > "$G/hub-$c.log" 2>&1; tail -20 "$G/hub-$c.log"
done
python3 -I - "$G" <<'P'
import glob,json,re,sys
G=sys.argv[1];code=0
for c,want in(('green',True),('red',False)):
    w=json.load(open(f'{G}/worker-{c}.json'));text=open(f'{G}/hub-{c}.log',errors='replace').read()
    row=re.search(r'^\[check\] exit (\d+), +(\d+) pass (\d+) fail ',text,re.M);folder=re.search(r'worst exit \d+, logs (.+)$',text,re.M)
    if not row or not folder:print(c,': no verdict from the hub');sys.exit(5)
    logs=''.join(open(p,errors='replace').read() for p in glob.glob(folder[1]+'/*.log'))
    skip=re.search(r'^\s*(\d+) skip\b',logs,re.M)
    names=sorted({n for n in (m.strip() for m in re.findall(r'^\s*\(fail\) (.*?)(?: \[[\d.]+m?s\])?\s*$',logs,re.M)) if n and n!='(unnamed)'})
    h=dict(passed=row[1]=='0',**{'pass':int(row[2]),'fail':int(row[3]),'skip':int(skip[1]) if skip else 0},names=names)
    differ=[k for k in h if h[k]!=w[k]]
    print(f"{c}: worker {w['where']} passed={w['passed']} {w['pass']}/{w['fail']}/{w['skip']} {w['seconds']} s | hub passed={h['passed']} {h['pass']}/{h['fail']}/{h['skip']} | {'SAME' if not differ else 'DIFFER in '+', '.join(differ)}{'' if h['passed']==want else ' | the hub did not give the expected '+c}")
    for k in differ:
        if k=='names':print('  only worker:',sorted(set(w[k])-set(h[k])),'\n  only hub:',sorted(set(h[k])-set(w[k])))
    print('  hub:',next((l for l in reversed(text.split('\n')) if l.startswith('OFFICIAL')),'no OFFICIAL line')[:200])
    if differ or h['passed']!=want:code=1
sys.exit(code)
P
