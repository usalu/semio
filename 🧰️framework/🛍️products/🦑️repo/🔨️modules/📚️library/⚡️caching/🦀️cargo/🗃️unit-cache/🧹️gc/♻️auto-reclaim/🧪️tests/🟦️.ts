import {expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json";
import nativeSchema from "../../../../../../🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧬️schema/🔣️.json";
import nativeFlow from "../../../../../../🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧪️tests/🧫️fixtures/reclaim.json";
import fixture from "./🧫️fixtures/🔣️.json";
import admission from "./🧫️fixtures/admission.json";
import {autoReclaimTextV1,collectRustImageV1,requestRustImageReclaimV1,RUST_IMAGE_RECLAIM_POLICY_V1,rustImageReclaimRuleV1,rustImageAdmissionReclaimRuleV1,type RustImageReclaimRequestV1} from "../🟦️.ts";
import type {NativeReclaimResultV1,NativeReclaimRunV1} from "../../🦀️native/🟦️.ts";
import {cacheLedgerV1,cacheReclaimShareBytesV1} from "../../../../../💾️storage/🧾️ledger/🟦️.ts";
import {incrementalLockPathV1} from "../../🌱️incremental/🟦️.ts";
import {measurePhysicalVolumeV1} from "../../🟦️.ts";
const noNative=async()=>({code:0,stdout:"bytes=0\n"});

const GIB=1024**3,rule={softAvailableBytes:12*GIB,targetAvailableBytes:20*GIB},hour=3_600_000;
const scratch=():string=>realpathSync(mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"ar-")));
const volume=(freeBytes:number)=>({volumeBytes:96*GIB,freeBytes});
const ajv=new Ajv({strict:true});ajv.addSchema(schema,"auto.json");ajv.addSchema(nativeSchema,"native.json");
type Seen={args:readonly string[];answers:unknown[];reports:string[]};
const scripted=(seen:Seen[],result:Readonly<{outcome:string;availableBytes:number;freedBytes:number}>,options:Readonly<{code?:number;lines?:readonly string[];asks?:number;before?:()=>void}>={}):NativeReclaimRunV1=>async request=>{
 const row:Seen={args:request.args,answers:[],reports:[]};seen.push(row);options.before?.();
 for(let at=0;at<(options.asks??1);at++)request.onOutput("?measure",text=>{row.answers.push(JSON.parse(text));});
 for(const line of options.lines??[])request.onReport(line);
 request.onOutput("result="+JSON.stringify(result),()=>{});
 return{code:options.code??0};
};
const base=(root:string,lines:string[],extra:Partial<RustImageReclaimRequestV1>={}):RustImageReclaimRequestV1=>({root,capacityBytes:96*GIB,rule,language:"en",report:line=>{lines.push(line);},...extra});

test("the native flow fixture is closed under the native schema and the share fixture under its own",()=>{
 const flow=ajv.compile({$ref:"native.json#/definitions/ReclaimVectors"});expect(flow(nativeFlow),JSON.stringify(flow.errors)).toBe(true);
 const shares=ajv.compile({$ref:"auto.json#/definitions/Vectors"});expect(shares(fixture),JSON.stringify(shares.errors)).toBe(true);
});

test("native reclaim vectors and follower outcomes match an independent SQLite oracle",()=>{
 const run=Bun.spawnSync(["python3","-I","-c",`import json,sqlite3,sys
x=json.load(sys.stdin); db=sqlite3.connect(':memory:')
v=[]
for r in x['vectors']:
 a=r['availableBytes']; rule=r['rule']
 due,demand=db.execute('select ? < ?, case when ? < ? then max(0,?-?) else 0 end',(a,rule['softAvailableBytes'],a,rule['softAvailableBytes'],rule['targetAvailableBytes'],a)).fetchone()
 v.append({'due':bool(due),'demandBytes':demand})
f=[]
for r in x['followers']:
 cutoff=120000 if r.get('availableAfterWaitGiB',1)>=6 else 30000
 out,count,releases=db.execute("select case when ? then 'joined' when ? then 'cancelled' when ? < ? then 'cooling' else 'nothing' end, case when not ? and not ? and ? >= ? then 1 else 0 end, case when ? then 0 else 1 end",(r['restored'],r['cancelled'],r['stampAgeMilliseconds'],cutoff,r['restored'],r['cancelled'],r['stampAgeMilliseconds'],cutoff,r['restored'])).fetchone()
 f.append({'outcome':out,'collections':count,'releases':releases})
print(json.dumps({'vectors':v,'followers':f}))`],{stdin:new TextEncoder().encode(JSON.stringify(nativeFlow))});
 expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 const oracle=JSON.parse(new TextDecoder().decode(run.stdout));
 expect(oracle.vectors).toEqual(nativeFlow.vectors.map(({due,demandBytes})=>({due,demandBytes})));
 expect(oracle.followers).toEqual(nativeFlow.followers.map(({outcome,collections,releases})=>({outcome,collections,releases})));
});

test("the share rule of the ledger resolves to the vectors and an independent Python oracle for 30, 64 and 96 GiB partitions",()=>{
 const ajv=new Ajv({strict:true});ajv.addSchema(schema,"auto.json");
 const validate=ajv.compile({$ref:"auto.json#/definitions/Vectors"});expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const run=Bun.spawnSync(["python3","-I","-c","import json,sys\nrows=json.load(sys.stdin)\nout=[]\nfor row in rows:\n v=row['volumeBytes'];s=row['share']\n def part(bp,fl):\n  x=v*bp//10000\n  return max(x,min(fl,x*3//2))\n out.append({'softAvailableBytes':part(s['softBasisPoints'],s['softFloorBytes']),'targetAvailableBytes':part(s['targetBasisPoints'],s['targetFloorBytes'])})\nprint(json.dumps(out))"],{stdin:new TextEncoder().encode(JSON.stringify(fixture.shares))});
 expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 const oracle=JSON.parse(new TextDecoder().decode(run.stdout)) as {softAvailableBytes:number;targetAvailableBytes:number}[],declared=cacheLedgerV1().areas.find(row=>row.id==="cargo-store")!.reclaimShare!;
 fixture.shares.forEach((row,at)=>{
  const expected={softAvailableBytes:row.softAvailableBytes,targetAvailableBytes:row.targetAvailableBytes};
  expect(cacheReclaimShareBytesV1(row.share,row.volumeBytes),row.name).toEqual(expected);expect(oracle[at],row.name).toEqual(expected);
  expect(row.share,row.name).toEqual(declared);expect(rustImageReclaimRuleV1(row.volumeBytes),row.name).toEqual(expected);
  expect(row.softAvailableBytes).toBeLessThan(row.targetAvailableBytes);expect(row.targetAvailableBytes).toBeLessThanOrEqual(row.volumeBytes/2);
 });
});

test("the ledger declares the soft threshold and the target of the Rust image as a share of the image volume for every image size, the message is bilingual with the same placeholders",()=>{
 const resolved=[1,4,16,48,96,1024].map(size=>[size,rustImageReclaimRuleV1(size*GIB)] as const);
 for(const [size,row] of resolved){expect(row.softAvailableBytes,String(size)).toBeLessThan(row.targetAvailableBytes);expect(row.targetAvailableBytes).toBeLessThanOrEqual(size*GIB/2);}
 expect(rustImageReclaimRuleV1(96*GIB)).toEqual({softAvailableBytes:Math.floor(96*GIB*0.15),targetAvailableBytes:24*GIB});
 expect(rustImageReclaimRuleV1(16*GIB)).toEqual({softAvailableBytes:Math.floor(16*GIB*0.15),targetAvailableBytes:4*GIB});
 for(const [name,row] of Object.entries(schema.definitions.Messages.const)){
  const holes=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]).sort();
  expect(holes(row.en),name).toEqual(holes(row.de));expect(row.en).not.toBe(row.de);
 }
 expect(autoReclaimTextV1("joined",{free:"13.0"},"de")).toContain("13.0 GiB");expect(RUST_IMAGE_RECLAIM_POLICY_V1.claim).toBe("rust-image-reclaim");
});

test("a request asks the native area to reclaim the unit root of its image, answers its measurement and the rule of the ledger for the volume, forwards its report and returns its outcome",async()=>{
 const image=scratch(),root=join(image,"u");mkdirSync(root,{recursive:true});
 try{
  const seen:Seen[]=[],lines:string[]=[];
  const done={outcome:"reclaimed",availableBytes:25*GIB,freedBytes:23*GIB};
  const result=await requestRustImageReclaimV1({...base(root,lines,{measure:()=>volume(2*GIB),rule:rustImageReclaimRuleV1,language:"de",reclaim:scripted(seen,done,{lines:["[repo cargo] hello"]})})});
  expect(result).toEqual((done) as never);expect(lines).toEqual(["[repo cargo] hello"]);
  expect(seen[0]!.args).toEqual(["cache","gc","--area=cargo-unit-hashes","--request","--store="+root,"--language=de"]);
  expect(seen[0]!.answers).toEqual([{volumeBytes:96*GIB,freeBytes:2*GIB,...rustImageReclaimRuleV1(96*GIB)}]);
  const unmeasured:Seen[]=[];await requestRustImageReclaimV1(base(root,[],{measure:()=>({volumeBytes:96*GIB,freeBytes:96*GIB,unmeasured:true}),reclaim:scripted(unmeasured,done)}));
  expect(unmeasured[0]!.answers).toEqual([{volumeBytes:96*GIB,freeBytes:96*GIB,unmeasured:true,softAvailableBytes:0,targetAvailableBytes:1}]);
  const outside:Seen[]=[];expect((await requestRustImageReclaimV1(base(join(root,"x"),[],{reclaim:scripted(outside,done)}))).outcome).toBe("not-due");expect(outside).toEqual([]);
 }finally{rmSync(image,{recursive:true,force:true});}
});

test("an unavailable native claim returns its distinct wire outcome and forwards the report",async()=>{
 const image=scratch(),root=join(image,"u");mkdirSync(root,{recursive:true});
 try{
  const seen:Seen[]=[],lines:string[]=[],done:NativeReclaimResultV1={outcome:"unavailable",availableBytes:2*GIB,freedBytes:0};
  const result=await requestRustImageReclaimV1(base(root,lines,{measure:()=>volume(2*GIB),reclaim:scripted(seen,done,{lines:["reclaim control unavailable"]})}));
  expect(result).toEqual(done);expect(lines).toEqual(["reclaim control unavailable"]);expect(seen[0]!.answers).toHaveLength(1);
 }finally{rmSync(image,{recursive:true,force:true});}
});

test("a failing native request throws, a cancelled one throws the reason of the signal and an aborted signal never starts it",async()=>{
 const root=join(scratch(),"m","u");mkdirSync(root,{recursive:true});
 try{
  const none={outcome:"nothing",availableBytes:0,freedBytes:0};
  await expect(requestRustImageReclaimV1(base(root,[],{measure:()=>volume(GIB),reclaim:scripted([],none,{code:1})}))).rejects.toThrow("exit code 1");
  await expect(requestRustImageReclaimV1(base(root,[],{measure:()=>volume(GIB),reclaim:async()=>({code:0})}))).rejects.toThrow("exit code 0");
  await expect(requestRustImageReclaimV1(base(root,[],{measure:()=>volume(GIB),reclaim:scripted([],none,{code:130})}))).rejects.toThrow("cancelled");
  const stop=new AbortController(),seen:Seen[]=[];stop.abort(new Error("stopped"));
  await expect(requestRustImageReclaimV1(base(root,[],{signal:stop.signal,measure:()=>volume(GIB),reclaim:scripted(seen,none)}))).rejects.toThrow("stopped");expect(seen).toEqual([]);
 }finally{rmSync(join(root,"..",".."),{recursive:true,force:true});}
});

function session(store:string,crate:string,name:string,ageMs:number,bytes:number):string{
 const directory=join(store,"b","p","prototype","incremental",crate,name);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"dep-graph.bin"),Buffer.alloc(bytes,1));
 const time=new Date(Date.now()-ageMs);utimesSync(directory,time,time);const path=incrementalLockPathV1(directory);writeFileSync(path,"");utimesSync(path,time,time);return directory;
}

test("units a running build holds are never removed: the real collectors free the quiet ones and keep the held and the fresh ones",async()=>{
 const image=scratch(),store=join(image,"m"),root=join(store,"u");mkdirSync(root,{recursive:true});
 try{
  const old=session(store,"a-1","s-1-aaa-h1",3*hour,40_000),live=session(store,"b-1","s-2-bbb-h2",3*hour,40_000),fresh=session(store,"c-1","s-3-ccc-h3",1000,40_000),lines:string[]=[],progress:string[]=[];
  const stat=lstatSync(join(old,"dep-graph.bin")),expectedBytes=Math.round((stat.blocks??Math.ceil(stat.size/512))*512/Math.max(1,stat.nlink));
  const measure=()=>volume((existsSync(old)?2:20)*GIB);
  const collected=await collectRustImageV1(store,{native:noNative,dryRun:false,language:"de",demandBytes:18*GIB,quotaBytes:0,measure,lock:path=>path===incrementalLockPathV1(live)?"held":"missing",write:line=>{lines.push(line);},control:collector=>({signal:new AbortController().signal,progress:(done,total,phase)=>{progress.push(collector+":"+phase);}})});
  expect(collected).toBe(expectedBytes);expect(existsSync(old)).toBe(false);expect(existsSync(live)).toBe(true);expect(existsSync(fresh)).toBe(true);
  expect(progress.length).toBeGreaterThan(0);expect(lines.some(line=>line.includes("Inkrementsitzungen"))).toBe(true);
 }finally{rmSync(image,{recursive:true,force:true});}
});



test("native admission sizes reclaim from the measured and capped volume",()=>{
 const validate=ajv.compile({$ref:"auto.json#/definitions/AdmissionVector"}),share=cacheLedgerV1().areas.find(row=>row.id==="cargo-store")!.reclaimShare!;
 const run=Bun.spawnSync(["python3","-I","-c","import json,sys\nr=json.load(sys.stdin)\ndef part(v,b,f):\n x=v*b//10000\n return max(x,min(f,x*3//2))\nout=[]\nfor a in r['rows']:\n v=None if a['unmeasured'] else min(a['capacityBytes'] or a['volumeBytes'],a['volumeBytes'])\n s=r['share']\n out.append(None if v is None else {'softAvailableBytes':part(v,s['softBasisPoints'],s['softFloorBytes']),'targetAvailableBytes':part(v,s['targetBasisPoints'],s['targetFloorBytes'])})\nprint(json.dumps(out))"],{stdin:new TextEncoder().encode(JSON.stringify({rows:admission,share}))});
 expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);const oracle=JSON.parse(new TextDecoder().decode(run.stdout));
 admission.forEach((row,i)=>{expect(validate(row),JSON.stringify(validate.errors)).toBe(true);expect(row.basisBytes).toBe(row.unmeasured?null:Math.min(row.capacityBytes||row.volumeBytes,row.volumeBytes));expect(rustImageAdmissionReclaimRuleV1(row.capacityBytes,{volumeBytes:row.volumeBytes,freeBytes:0,...row.unmeasured?{unmeasured:true as const}:{}})??null).toEqual(oracle[i]);});
});


test("physical measurement distinguishes host counters from an unknown envelope",()=>{
 for(const row of admission){const facts=measurePhysicalVolumeV1("physical",row.capacityBytes,()=>row.unmeasured?undefined:{totalBytes:row.volumeBytes,availableBytes:Math.floor(row.volumeBytes/2)});expect(facts.unmeasured===true).toBe(row.unmeasured);if(!row.unmeasured){expect(facts.volumeBytes).toBe(row.volumeBytes);expect(facts.freeBytes).toBe(Math.floor(row.volumeBytes/2));}else expect(rustImageAdmissionReclaimRuleV1(row.capacityBytes,facts)).toBeUndefined();}
 expect(measurePhysicalVolumeV1("unknown",42,()=>({totalBytes:undefined,availableBytes:5}))).toEqual({volumeBytes:42,freeBytes:42,unmeasured:true});
});
