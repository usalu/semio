"""📏️ Builds `type-check-books-its-peak-stage`: a type check asks a worker for what checks of its size measured, the compiler is stopped by its own heap limit inside that booking, and the check is repeated once with more, elsewhere. Sits after `inner-test-under-its-grant-stage`. Usage: python3 -I type-check-books-its-peak-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='type-check-books-its-peak-stage';S=H+ID+'/'
UNDER=['inner-test-under-its-grant-stage','test-jobs-start-no-publication-stage']
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/';Y=B+'🔬️typecheck/';E=B+'🌐️remote-execution/';C=E+'🚀️offload/🔬️checkout-test/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
sha=lambda b:hashlib.sha256(b).hexdigest()
def source(p):
    live=open(R+p,'rb').read()
    for s in UNDER:
        d=json.load(open(H+s+'/stage.json'))
        if p in d['bases'] and os.path.exists(H+s+'/tree/'+p) and open(H+s+'/tree/'+p,'rb').read()!=live:return open(H+s+'/tree/'+p,'rb').read()
    return live
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def edit(p,*pairs):
    b=source(p);bases[p]=sha(b);open(S+'base/'+sha(b),'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-60:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t);return t
def new(p,t):bases[p]=None;put(p,t)
WITHIN='"../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/'
LADDER=[3072,5632,8448];FILES=[40,120];OVERHEAD=768

policy=edit(Y+'🔣️.json',('"capacity": {"firstRunMegabytes": 8448, "minimumMegabytes": 1024}','"capacity": {"firstRunMegabytes": 8448, "minimumMegabytes": 1024, "ladderMegabytes": [3072, 5632, 8448], "ladderFiles": [40, 120], "overheadMegabytes": 768}'));json.loads(policy)
schema=edit(Y+'🧬️schema/🔣️.json',('''              "required": ["firstRunMegabytes", "minimumMegabytes"],
              "properties": {"firstRunMegabytes": {"type": "integer", "minimum": 512}, "minimumMegabytes": {"type": "integer", "minimum": 512}}''','''              "required": ["firstRunMegabytes", "minimumMegabytes", "ladderMegabytes", "ladderFiles", "overheadMegabytes"],
              "properties": {"firstRunMegabytes": {"type": "integer", "minimum": 512}, "minimumMegabytes": {"type": "integer", "minimum": 512}, "ladderMegabytes": {"type": "array", "minItems": 1, "items": {"type": "integer", "minimum": 512}}, "ladderFiles": {"type": "array", "items": {"type": "integer", "minimum": 1}}, "overheadMegabytes": {"type": "integer", "minimum": 0}}'''));json.loads(schema)

edit(Y+'🛂️capacity/🟦️.ts',
('import {hostRunRoomMegabytesV1} from','import {HOST_WITHIN_V1,hostWithinLineV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪆️within/🟦️.ts";\nimport {readLiveHostGrantV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";\nimport {hostRunRoomMegabytesV1} from'),
('''/** 🎟️ Admits one compiler process''','''/** 🪜️ The booking a check is repeated with after it outgrew `megabytes`: the next rung of the ladder, the top one past it. */
export const typecheckNextMegabytesV1=(megabytes:number,rungs:readonly number[]=policyV1.compiler.capacity.ladderMegabytes):number=>rungs.find(rung=>rung>megabytes)??rungs[rungs.length-1]!;

/** 🎟️ Admits one compiler process'''),
(''' const store=readHostEstimateStoreV1(directory),nowMs=Date.now(),''',''' const named=environment[HOST_WITHIN_V1.environment],outer=named===undefined?undefined:readLiveHostGrantV1(environment,named,policy),job=outer?.priority==="lent"?outer:undefined;
 const store=readHostEstimateStoreV1(directory),nowMs=Date.now(),'''),
('fixedMegabytes:booking.megabytes,minimumMegabytes:booking.megabytes,','fixedMegabytes:job?.reservedMegabytes??booking.megabytes,minimumMegabytes:job===undefined?booking.megabytes:Math.min(job.reservedMegabytes,policyV1.compiler.capacity.minimumMegabytes),'),
(' const request=rampHostRequestV1(declared,declared,estimateHostRatioV1(policy,store,lineage,nowMs),booking.source==="measured");',' const request=job!==undefined?declared:rampHostRequestV1(declared,declared,estimateHostRatioV1(policy,store,lineage,nowMs),booking.source==="measured");'),
('const learn=async(run:HostRunV1):Promise<void>=>{if(!learnableHostRunV1(','const learn=async(run:HostRunV1):Promise<void>=>{if(job!==undefined||!learnableHostRunV1('),
('  if(!booking.fits)throw','  if(job===undefined&&!booking.fits)throw'),
('   if(!handle.inherited&&granted<booking.megabytes)throw','   if(job===undefined&&!handle.inherited&&granted<booking.megabytes)throw'),
('heap=Math.min(typecheckHeapMegabytesV1(policyV1,host.totalMegabytes),granted);','heap=job===undefined?Math.min(typecheckHeapMegabytesV1(policyV1,host.totalMegabytes),granted):Math.max(512,granted-policyV1.compiler.capacity.overheadMegabytes);'),
('   return body({...child,NODE_OPTIONS:typecheckHeapOptionsV1(child.NODE_OPTIONS??"",heap)},handle.preempted?AbortSignal.any([control.signal,handle.preempted]):control.signal);',
'''   const ran=body({...child,NODE_OPTIONS:typecheckHeapOptionsV1(child.NODE_OPTIONS??"",heap)},handle.preempted?AbortSignal.any([control.signal,handle.preempted]):control.signal);
   return job===undefined?ran:ran.catch(error=>{
    if(/heap out of memory|spawn node ENOENT/u.test(String(error)))process.stderr.write(hostWithinLineV1(job.id,job.reservedMegabytes,typecheckNextMegabytesV1(job.reservedMegabytes))+"\\n");
    throw error;
   });'''))

edit(Y+'🟦️.ts',
('import {typecheckHeapMegabytesV1} from "./🧠️heap/🟦️.ts";\n','import {typecheckHeapMegabytesV1} from "./🧠️heap/🟦️.ts";\nimport {HOST_WITHIN_V1} from '+WITHIN+'🪆️within/🟦️.ts";\n'),
('if(process.env[nativeCompiler.definitions.Port.const.environment]){','if(process.env[nativeCompiler.definitions.Port.const.environment]&&environment[HOST_WITHIN_V1.environment]===undefined){'),
('const child=spawn(process.execPath,[request.script,"-p",','const child=spawn(environment[HOST_WITHIN_V1.environment]===undefined?process.execPath:"node",[request.script,"-p",'),
('if(status===null&&!stopped){fail(new Error([signal??"U','if((status===null||status===134)&&!stopped){fail(new Error([signal??"U'))

P=C+'📐️policy/🟦️.ts'
edit(P,
('export const checkoutTestPeakKeyV1=(klass:RemoteExecutionNeedClassV1,file:string):string=>klass==="test-file"?`${klass}_${createHash("sha256").update(file).digest("hex").slice(0,16)}`:klass;',
 'export const checkoutTestPeakKeyV1=(klass:RemoteExecutionNeedClassV1,file:string,files=0):string=>klass==="test-file"?`${klass}_${createHash("sha256").update(file).digest("hex").slice(0,16)}`:klass==="typecheck"?`${klass}_${typecheckSizeV1(files)}`:klass;'),
('every other gate (type check, cargo) by its kind. */','a type check by how many files it names (`compiler.capacity.ladderFiles` of the type check), a cargo gate by its kind. */'),
('''/** 🔑️ The key under which''','''/** 📐️ The size of a type check of `files` named files: 0 for the smallest rung of the ladder. */
export const typecheckSizeV1=(files:number):number=>typecheck.compiler.capacity.ladderFiles.filter(limit=>files>limit).length;

/** 🌱️ What a gate asks for while nothing of its kind and size was measured: for a type check the rung of its size, else nothing (the class of the worker decides).
 * @see ../../../../🔬️typecheck/🧪️tests/📏️booked-by-size/🔣️.json */
export const checkoutTestFirstMegabytesV1=(klass:RemoteExecutionNeedClassV1,files:number):number|undefined=>klass==="typecheck"?typecheck.compiler.capacity.ladderMegabytes[typecheckSizeV1(files)]:undefined;

/** 👂️ What a worker said a job needs that outgrew its booking, and which machine stopped it; `undefined` for every other answer. Pure. */
export function checkoutTestOutgrownV1(detail:string):Readonly<{needed:number;origin:string}>|undefined{
 const found=/\\[needs (\\d+) MB after ([A-Za-z0-9._-]+)\\]/u.exec(detail);
 return found===null?undefined:{needed:Number(found[1]),origin:found[2]!};
}

/** 🔑️ The key under which'''),
('import schema from "../🧬️schema/🔣️.json" with {type:"json"};\n','import schema from "../🧬️schema/🔣️.json" with {type:"json"};\nimport typecheck from "../../../../🔬️typecheck/🔣️.json" with {type:"json"};\n'))

K=C+'🔌️client/🟦️.ts'
edit(K,
('checkoutTestNeedV1,checkoutTestPeakKeyV1,','checkoutTestNeedV1,checkoutTestPeakKeyV1,checkoutTestFirstMegabytesV1,checkoutTestOutgrownV1,'),
('peakKey=checkoutTestPeakKeyV1(klass,input.file);','files=input.overlay?.value.gate.paths.length??0,peakKey=checkoutTestPeakKeyV1(klass,input.file,files);'),
('const avoided=new Set([...input.avoid??[],...silent]),need=checkoutTestNeedV1(input.needMegabytes,readUnitPeakV1(peaks,peakKey,1));','const avoided=new Set([...input.avoid??[],...silent]);\n  let need=checkoutTestNeedV1(input.needMegabytes??checkoutTestFirstMegabytesV1(klass,files),readUnitPeakV1(peaks,peakKey,1));'),
('    try{last=await attempt(pin);}finally{if(pin!==undefined)input.claim?.delete(pin);}\n','''    try{last=await attempt(pin);}finally{if(pin!==undefined)input.claim?.delete(pin);}
    const outgrown=klass==="typecheck"&&last.kind==="local"?checkoutTestOutgrownV1(last.detail):undefined;
    if(last.kind==="local"&&outgrown!==undefined){
     const learn=(megabytes:number):void=>{writeUnitPeakV1(peaks,peakKey,Math.ceil(megabytes*10000/policy.measured.marginBasisPoints),1,true);};
     learn(outgrown.needed);
     if(worker!==undefined||need===undefined||outgrown.needed<=need)return local("no-compatible-worker",last.detail);
     need=outgrown.needed;avoided.add(outgrown.origin);
     const again=await attempt(undefined),still=again.kind==="local"?checkoutTestOutgrownV1(again.detail):undefined;
     if(again.kind!=="local"||still===undefined)return again;
     learn(still.needed);
     return local("no-compatible-worker",again.detail);
    }
'''))

edit(E+'🗓️scheduler/🟦️.ts',
('    if(!operation.platform.some(row=>row.name===OFFLOAD_POLICY_V1.property.pin)&&placementAnyCandidateV1(','    const outgrown=said.startsWith("[needs ");\n    if(!outgrown&&!operation.platform.some(row=>row.name===OFFLOAD_POLICY_V1.property.pin)&&placementAnyCandidateV1('),
('    else if(operation.offload){this.counters.offloadRejected++;','    else if(operation.offload||outgrown){this.counters.offloadRejected++;'))

edit(E+'👷️worker/🟦️.ts',('status:{code:8,message:`${hostWithinTextV1("en",','status:{code:8,message:`[needs ${short.needed} MB after ${checkoutRun!.origin}] ${hostWithinTextV1("en",'))

D=Y+'🧪️tests/📏️booked-by-size/'
measured=[(8,853),(13,841),(16,909),(5,1161),(5,851),(5,2008),(6,2213),(13,1356),(14,2447),(26,2404),(27,2443),(34,2368),(87,4408),(94,3200)]
new(D+'🔣️.json',json.dumps({
"checks":[{"files":f,"measured":m,"predicted":LADDER[sum(f>x for x in FILES)]} for f,m in measured],
"sizes":[{"files":f,"key":"typecheck_%d"%i,"first":LADDER[i]} for f,i in [(0,0),(1,0),(40,0),(41,1),(120,1),(121,2),(900,2)]],
"next":[{"booked":b,"expected":e} for b,e in [(1024,3072),(3072,5632),(5632,8448),(8448,8448)]],
"said":[{"detail":"refused by memory saying [needs 5632 MB after g1-m07] this job holds 3072 MB","expected":{"needed":5632,"origin":"g1-m07"}},{"detail":"the machine has no headroom: memory","expected":None}],
"capacity":{"job":3072,"heap":2304}},indent=1)+'\n')
new(D+'🐍️.py','''"""📏️ Independent Python oracle of `🔣️.json`: the rung a type check of so many files books first, the rung it is repeated with, what a worker's answer says and the heap inside a job's grant. Usage: python3 -I 🐍️.py <policy of the type check>"""
import json,os,re,sys
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
C=json.load(open(sys.argv[1],encoding="utf8"))["compiler"]["capacity"]

def size(files):return sum(files>limit for limit in C["ladderFiles"])
def said(detail):
    found=re.search(r"\\[needs (\\d+) MB after ([A-Za-z0-9._-]+)\\]",detail)
    return {"needed":int(found[1]),"origin":found[2]} if found else None

print(json.dumps({"checks":[C["ladderMegabytes"][size(row["files"])] for row in F["checks"]],"sizes":[{"files":row["files"],"key":"typecheck_%d"%size(row["files"]),"first":C["ladderMegabytes"][size(row["files"])]} for row in F["sizes"]],
"next":[next((rung for rung in C["ladderMegabytes"] if rung>row["booked"]),C["ladderMegabytes"][-1]) for row in F["next"]],"said":[said(row["detail"]) for row in F["said"]],"heap":F["capacity"]["job"]-C["overheadMegabytes"]}))
''')
new(D+'🟦️.ts','''/** 📏️ Contract: a type check books by its size, its compiler is stopped by its own heap limit, and inside a job it takes the job's grant.
 * @see ../../🛂️capacity/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1} from "../../../🌡️host-capacity/🎛️control/🟦️.ts";
import {newHostCapacityIdV1,withHostCapacityV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import {HOST_WITHIN_V1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪆️within/🟦️.ts";
import {typecheckNextMegabytesV1,withTypecheckCompilerCapacityV1} from "../../🛂️capacity/🟦️.ts";
import {checkoutTestFirstMegabytesV1,checkoutTestOutgrownV1,checkoutTestPeakKeyV1} from "../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import fixture from "./🔣️.json";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the first booking covers every measured check with a margin, as the independent oracle says",()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"..","..","🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const want=JSON.parse(run.stdout) as {checks:number[];sizes:unknown[];next:number[];said:unknown[];heap:number};
 fixture.checks.forEach((row,index)=>{
  const got=checkoutTestFirstMegabytesV1("typecheck",row.files)!;
  expect({files:row.files,got}).toEqual({files:row.files,got:row.predicted});expect(want.checks[index]).toBe(row.predicted);
  expect(got,"files "+row.files).toBeGreaterThanOrEqual(Math.ceil(row.measured*1.2));
 });
 expect(fixture.sizes.map(row=>({files:row.files,key:checkoutTestPeakKeyV1("typecheck","a.ts",row.files),first:checkoutTestFirstMegabytesV1("typecheck",row.files)}))).toEqual(fixture.sizes);
 expect(want.sizes).toEqual(fixture.sizes);
 expect(fixture.next.map(row=>typecheckNextMegabytesV1(row.booked))).toEqual(fixture.next.map(row=>row.expected));expect(want.next).toEqual(fixture.next.map(row=>row.expected));
 expect(fixture.said.map(row=>checkoutTestOutgrownV1(row.detail)??null)).toEqual(fixture.said.map(row=>row.expected));expect(want.said).toEqual(fixture.said.map(row=>row.expected));
 expect(want.heap).toBe(fixture.capacity.heap);
});

test("a compiler under a heap limit ends by itself at the limit, whatever the machine has free",()=>{
 const run=spawnSync("node",["--max-old-space-size=64","-e","const held=[];for(;;)held.push(new Array(100000).fill({at:held.length}));"],{encoding:"utf8",timeout:60000});
 expect(run.status===null||run.status===134).toBe(true);
 expect(run.stderr).toContain("heap out of memory");
});

test("inside a job the compiler takes the grant of the job and says what to book when it outgrows it",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"booked-"));roots.push(directory);
 const environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"},control=createCapacityControlV1(),lines:string[]=[],write=process.stderr.write.bind(process.stderr);
 const outer={id:newHostCapacityIdV1(),operation:"command",priority:"lent" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:fixture.capacity.job,perJobMegabytes:0,cpuPerJob:1,label:"fleet:typecheck"};
 try{
  await withHostCapacityV1({directory,policy:BUILD_HOST_CAPACITY_POLICY_V1,request:outer,control:control.control,environment,write:()=>undefined,sample:async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:16000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null},swappedOutMegabytes:0})},async()=>{
   process.stderr.write=((chunk:string)=>{lines.push(String(chunk));return true;}) as never;
   const hold=(async(options:{request:{fixedMegabytes:number}},body:(handle:unknown)=>Promise<unknown>)=>body({reservedMegabytes:options.request.fixedMegabytes,bypassed:false,inherited:false,environment:{}})) as never;
   await expect(withTypecheckCompilerCapacityV1({...environment,[HOST_WITHIN_V1.environment]:outer.id},undefined,async child=>{
    expect(child.NODE_OPTIONS).toContain("--max-old-space-size="+fixture.capacity.heap);
    throw Error("FATAL ERROR: Reached heap limit Allocation failed - JavaScript heap out of memory");
   },hold)).rejects.toThrow("heap out of memory");
  });
 }finally{process.stderr.write=write;control.dispose();}
 expect(lines.join("")).toContain("[capacity:outgrown "+outer.id+"] held="+fixture.capacity.job+" needed="+typecheckNextMegabytesV1(fixture.capacity.job));
});
''')
json.dump({"version":1,"id":ID,"lane":"agent","title":"A type check books what its size measured and is stopped at it","after":UNDER,"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
