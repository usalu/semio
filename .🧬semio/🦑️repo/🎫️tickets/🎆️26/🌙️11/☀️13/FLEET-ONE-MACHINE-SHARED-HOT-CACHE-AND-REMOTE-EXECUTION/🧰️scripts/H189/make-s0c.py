"""H189: builds SP/H189/s0c = the not-verified record, the per-file bound and the removal of the pre-apply live rerun on top of the rebased H169 stage (H189/h169r). usage: python3 make-s0c.py <SP>"""
import hashlib,json,os,re,shutil,sys
SP=sys.argv[1]+"/";H=SP+"H189/h169r/";OUT=SP+"H189/s0c/"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/"
shutil.rmtree(OUT,ignore_errors=True);os.makedirs(OUT+"base")
def rd(p):return open(p,encoding="utf8").read()
def sha(p):return hashlib.sha256(open(p,"rb").read()).hexdigest()
files=["🔬️gates/🟦️.ts","🛰️remote/🟦️.ts","🧭️flow/🟦️.ts","🧬️schema/🔣️.json","📖️texts/🔣️.json","🔣️.json","🧪️tests/🟦️.ts"]
src={f:rd(H+"tree/"+L+f) for f in files}
bases={}
for f in files:
    h=sha(H+"tree/"+L+f);bases[L+f]=h;shutil.copy(H+"tree/"+L+f,OUT+"base/"+h)
def rep(f,a,b,count=1):
    s=src[f];assert s.count(a)==count,(f,s.count(a),a[:70]);src[f]=s.replace(a,b)
G="🔬️gates/🟦️.ts"
rep(G,'export type LandGateRowV1=Readonly<{id:LandGateIdV1;status:"passed"|"failed"|"skipped"|"unverified";seconds:number;detail:readonly string[]}>;',
'export type LandGateRowV1=Readonly<{id:LandGateIdV1;status:"passed"|"failed"|"skipped"|"unverified";seconds:number;detail:readonly string[];notVerified?:readonly string[]}>;')
rep(G,'export type LandTestOutcomeV1=Readonly<{passed:boolean;lines:readonly string[];failures?:readonly LandTestFailureV1[]}>;',
'''/** 🙈️ A test file that was not verified: its declared needs are unmet on the machine that ran it (`missing` says which), so it neither passed nor failed. */
export type LandNotVerifiedV1=Readonly<{file:string;missing:string}>;
/** ⏱️ A test file stopped after waiting for a capacity grant longer than the declared bound; `holder` is the wait line it printed (who it was waiting behind). */
export type LandExpiredV1=Readonly<{file:string;holder:string}>;
export type LandTestOutcomeV1=Readonly<{passed:boolean;lines:readonly string[];failures?:readonly LandTestFailureV1[];notVerified?:readonly LandNotVerifiedV1[];expired?:readonly LandExpiredV1[]}>;''')
rep(G,'''/** 🧪️ The lines and typed failures of one `repo test-file --json` document: a file whose declared needs are unmet is shown as not verified and neither passes nor fails; every other file that did not pass names its failing tests, its status and the tail of its output. */
export function landTestRowsV1(result:unknown,limits:LandPolicyV1=readLandPolicyV1()):Readonly<{lines:readonly string[];failures:readonly LandTestFailureV1[]}>{
 const lines:string[]=[],failures:LandTestFailureV1[]=[];
 for(const row of (result as {files:readonly {file:string;status:string;error?:string;tail?:string;unverified?:readonly unknown[]}[]}).files)if(row.unverified!==undefined)lines.push(row.file+": "+row.status+" "+(row.error??""));
 else if(row.status!=="passed"){''','''/** 🧪️ The lines and typed failures of one `repo test-file --json` document: a file whose declared needs are unmet is not verified (listed with what is missing, neither passed nor failed); every other file that did not pass names its failing tests, its status and the tail of its output. */
export function landTestRowsV1(result:unknown,limits:LandPolicyV1=readLandPolicyV1()):Readonly<{lines:readonly string[];failures:readonly LandTestFailureV1[];notVerified:readonly LandNotVerifiedV1[]}>{
 const lines:string[]=[],failures:LandTestFailureV1[]=[],notVerified:LandNotVerifiedV1[]=[];
 for(const row of (result as {files:readonly {file:string;status:string;error?:string;tail?:string;unverified?:readonly unknown[]}[]}).files)if(row.unverified!==undefined)notVerified.push({file:row.file,missing:row.error??""});
 else if(row.status!=="passed"){''')
rep(G,' return {lines,failures};\n}\n\n/** ⚙️ The default test run (a file',''' return {lines,failures,notVerified};
}

/** 👂️ Watches the lines written to stderr for a wait on a capacity grant: `waiting()` is the first wait line since the last admission (and when it was seen), or undefined while nothing waits. */
export function landTapWaitsV1(rule:LandPolicyV1["gates"]["grantWait"],now:()=>number=Date.now):Readonly<{waiting:()=>Readonly<{since:number;line:string}>|undefined;release:()=>void}>{
 const original=process.stderr.write.bind(process.stderr);let held:{since:number;line:string}|undefined;
 process.stderr.write=((chunk:string|Uint8Array,...rest:unknown[])=>{
  for(const line of String(chunk).split("\\n")){
   if(rule.admitted.some(marker=>line.includes(marker)))held=undefined;
   else if(rule.waiting.some(marker=>line.includes(marker)))held={since:held?.since??now(),line:line.trim()};
  }
  return (original as (...values:unknown[])=>boolean)(chunk,...rest);
 }) as typeof process.stderr.write;
 return {waiting:()=>held,release:()=>{process.stderr.write=original;}};
}

/** 🔌️ The seams of the default test run; tests replace the command and the bound. */
export type LandTestSeamsV1=Readonly<{run?:typeof import("../../🔬️test-file/⌨️command/🟦️.ts").runTestFileCliV1;grantWaitMs?:number}>;

/** ⚙️ The default test run (a file''')
s=src[G];a=s.index("/** ⚙️ The default test run (a file");b=s.index("/** 🚦️ Runs the checks of a landing")
new='''/** ⚙️ The default test run: `repo test-file --json` per file, in the overlay, with the checkout-test offload switched off (a worker would run the live copy of the files, not the overlay). A file that waits for a capacity grant for longer than the declared bound (`gates.grantWait.milliseconds`) is stopped with the wait it printed named, so a file that cannot get its grant never waits out the timeout of the runner (a running file is bounded by the runner only); a file whose declared needs this machine cannot meet is reported as not verified with the missing needs, and neither passes silently nor refuses the landing. */
export async function landTestFilesV1(request:Readonly<{overlay:string;files:readonly string[];state?:string;signal?:AbortSignal}>,seams:LandTestSeamsV1={}):Promise<LandTestOutcomeV1>{
 const run=seams.run??(await import("../../🔬️test-file/⌨️command/🟦️.ts")).runTestFileCliV1,policy=readLandPolicyV1(),real=realpathSync(request.overlay),bound=seams.grantWaitMs??policy.gates.grantWait.milliseconds;
 const name=MACHINE_STATE_PROTOCOL_V1.environment,saved=process.env[name];
 if(request.state!==undefined)process.env[name]=request.state;
 const lines:string[]=[],failures:LandTestFailureV1[]=[],notVerified:LandNotVerifiedV1[]=[],expired:LandExpiredV1[]=[];let red=false;
 try{
  for(const file of request.files){
   if(request.signal?.aborted)break;
   const out:string[]=[],tap=landTapWaitsV1(policy.gates.grantWait);let handle:ReturnType<typeof setInterval>|undefined;
   try{
    const stopped=new Promise<"expired">(accept=>{handle=setInterval(()=>{const held=tap.waiting();if(held!==undefined&&Date.now()-held.since>=bound)accept("expired");},Math.max(5,Math.min(1000,Math.floor(bound/4))));});
    const code=await Promise.race([run(real,["--json","--",file],{...process.env,...policy.gates.offloadEnvironment},line=>out.push(line),{directory:real}),stopped]);
    if(code==="expired"){expired.push({file,holder:tap.waiting()?.line??""});continue;}
    if(code!==0)red=true;
   }finally{clearInterval(handle);tap.release();}
   let rows:ReturnType<typeof landTestRowsV1>;
   try{rows=landTestRowsV1(JSON.parse(out.join("\\n")),policy);}catch{rows={lines:out.slice(-6),failures:[],notVerified:[]};}
   lines.push(...rows.lines);failures.push(...rows.failures);notVerified.push(...rows.notVerified);
  }
 }finally{if(saved===undefined)delete process.env[name];else process.env[name]=saved;}
 return {passed:!red&&failures.length===0&&expired.length===0,lines,failures,notVerified,expired};
}

/** ⚙️ The default test run of the gates: the files one by one, each inside its bound (see `landTestFilesV1`). */
export const landTestsV1:NonNullable<LandGatePortsV1["tests"]>=request=>landTestFilesV1(request);

'''
src[G]=s[:a]+new+s[b:]
# judge
s=src[G];a=s.index(" const judge=async(");b=s.index(" const unverified=(error:unknown)")
judge=''' const judge=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean}>>=>{
  const notVerified=outcome.notVerified??[],expired=outcome.expired??[],shown=[...notVerified.map(row=>text("tests.not-verified",{file:row.file,missing:row.missing})),...expired.map(row=>text("tests.expired",{file:row.file,seconds:Math.round(limits.gates.grantWait.milliseconds/1000),holder:row.holder||"-"}))];
  if(outcome.passed||outcome.failures===undefined)return {...outcome,lines:[...shown,...outcome.lines]};
  const bound=outcome.failures.filter(row=>row.bound===true&&existsSync(join(input.root,row.file))&&ports.deferred!==undefined),fresh=outcome.failures.filter(row=>!bound.includes(row));
  for(const row of bound)ports.deferred!.push(row.file);
  const named=(row:LandTestFailureV1)=>row.names.length?text("tests.failed",{file:row.file,count:row.names.length,names:row.names.join("; ")}):text("tests.crashed",{file:row.file,detail:row.detail});
  return {passed:fresh.length===0&&expired.length===0&&bound.length>0,lines:[...shown,...bound.map(row=>text("tests.deferred",{file:row.file})),...fresh.map(named)],failures:fresh,notVerified,expired};
 };
'''
src[G]=s[:a]+judge+s[b:]
rep(G,'work:()=>Promise<{passed:boolean;lines:readonly string[];unverified?:boolean}>,key:string=id)','work:()=>Promise<{passed:boolean;lines:readonly string[];unverified?:boolean;notVerified?:readonly LandNotVerifiedV1[]}>,key:string=id)')
rep(G,'let outcome:{passed:boolean;lines:readonly string[];unverified?:boolean};','let outcome:{passed:boolean;lines:readonly string[];unverified?:boolean;notVerified?:readonly LandNotVerifiedV1[]};')
rep(G,'  const seconds=Math.round((now()-begin)/10)/100;\n  rows.push({id,status:outcome.unverified?"unverified":outcome.passed?"passed":"failed",seconds,detail:cut(outcome.lines)});',
'  const seconds=Math.round((now()-begin)/10)/100,files=outcome.notVerified?.map(row=>row.file)??[];\n  rows.push({id,status:outcome.unverified?"unverified":outcome.passed?"passed":"failed",seconds,detail:cut(outcome.lines),...files.length?{notVerified:files}:{}});')
rep(G,'''...row.lines],...row.failures?{failures:row.failures}:{}});''','''...row.lines],...row.failures?{failures:row.failures}:{},...row.notVerified?.length?{notVerified:row.notVerified}:{}});''')
# remote
R="🛰️remote/🟦️.ts"
rep(R,'import {landTestRowsV1,type LandTestFailureV1} from','import {landTestRowsV1,type LandNotVerifiedV1,type LandTestFailureV1} from')
rep(R,'lines:readonly string[];failures?:readonly LandTestFailureV1[]}>|','lines:readonly string[];failures?:readonly LandTestFailureV1[];notVerified?:readonly LandNotVerifiedV1[]}>|')
rep(R,'lines:rows.lines,failures:rows.failures});','lines:rows.lines,failures:rows.failures,notVerified:rows.notVerified});')
rep(R,'failures:verdicts.flatMap(row=>row.failures??[])};','failures:verdicts.flatMap(row=>row.failures??[]),notVerified:verdicts.flatMap(row=>row.notVerified??[])};')
# flow
F="🧭️flow/🟦️.ts"
rep(F,'gates:gates.map(row=>row.id+" "+row.status),','gates:gates.map(row=>row.id+" "+row.status+(row.notVerified?.length?" ("+text("landings.not-verified",{files:row.notVerified.join(", ")})+")":"")),')
# schema
S="🧬️schema/🔣️.json"
rep(S,'        "detail": {"type": "array", "items": {"type": "string"}}\n      }\n    },\n    "Result"','        "detail": {"type": "array", "items": {"type": "string"}},\n        "notVerified": {"type": "array", "minItems": 1, "items": {"type": "string", "minLength": 1}}\n      }\n    },\n    "Result"')
rep(S,'"workspaceBound", "debugMarker"','"workspaceBound", "grantWait", "debugMarker"')
rep(S,'            "workspaceBound": {"type": "array", "items": {"type": "string", "minLength": 3}},\n','            "workspaceBound": {"type": "array", "items": {"type": "string", "minLength": 3}},\n            "grantWait": {"type": "object", "additionalProperties": false, "required": ["milliseconds", "waiting", "admitted"], "properties": {"milliseconds": {"type": "integer", "minimum": 1000}, "waiting": {"type": "array", "minItems": 1, "items": {"type": "string", "minLength": 3}}, "admitted": {"type": "array", "minItems": 1, "items": {"type": "string", "minLength": 3}}}},\n')
rep("🔣️.json",'    "debugMarker"','    "grantWait": {"milliseconds": 120000, "waiting": ["[capacity] waiting"], "admitted": ["[capacity] admitted"]},\n    "debugMarker"')
T="📖️texts/🔣️.json"
rep(T,'    "tests.deferred": {','''    "tests.not-verified": {
      "en": "{file}: not verified, its declared needs are unmet on this machine: {missing}",
      "de": "{file}: nicht verifiziert, die deklarierten Voraussetzungen sind auf dieser Maschine nicht erfüllt: {missing}"
    },
    "tests.expired": {
      "en": "{file}: stopped after waiting {seconds} s for a capacity grant (the declared bound of a test file in the gate); waiting: {holder}",
      "de": "{file}: nach {seconds} s Warten auf eine Kapazitätszusage abgebrochen (die deklarierte Grenze einer Testdatei im Gate); wartet: {holder}"
    },
    "landings.not-verified": {
      "en": "not verified: {files}",
      "de": "nicht verifiziert: {files}"
    },
    "tests.deferred": {''')
for f in (S,T,"🔣️.json"):json.loads(src[f])
for f in files:
    p=OUT+"tree/"+L+f;os.makedirs(os.path.dirname(p),exist_ok=True);open(p,"w",encoding="utf8").write(src[f])
json.dump({"version":1,"id":"s0c","lane":"H189","title":"Land gate: test files run one by one inside a declared bound naming their wait, not-verified files recorded in result and landings, no live rerun before the apply (on top of the rebased H169 stage)","bases":dict(sorted(bases.items())),"deletes":[]},open(OUT+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
print("ok",len(files))
