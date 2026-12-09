import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {manifestAppliesV1,manifestCaptureV1,manifestEnvironmentV1,manifestGateV1,manifestKeepV1,manifestKeyV1,manifestReadV1,manifestTextV1,manifestWriteV1,retainManifestGateV1,type InputManifestV1} from "../🟦️.ts";
import {manifestSelectedEntriesV1,writeNativeManifestV1} from "../🚪️worker/🟦️.ts";
import {snapshotPublicationMembershipV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
const worker=():string=>{const path=process.env.SEMIO_TEST_SNAPSHOT_WORKER;if(!path)throw Error("SEMIO_TEST_SNAPSHOT_WORKER must name the repo binary built from this tree; this test never skips silently");return path;};

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-manifest-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const hash=(root:string,path:string):string|null=>{try{return createHash("sha256").update(readFileSync(join(root,path))).digest("hex");}catch{return null;}};
const cutOf=(root:string,paths:readonly string[])=>new Map(paths.map(path=>[path,hash(root,path)!] as const));
const base={sources:"sha256:s",toolchain:"t1",flags:["--release"]};

test("the applies table equals an independent Python implementation and the declared expectations",()=>{
 const other=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout);
 const rows=fixture.applies as unknown as readonly {name:string;files:Record<string,string|null>;lock:Record<string,string>;live:Record<string,string>;adopted:Record<string,string>;publish:string;changed:string[]}[];
 const mine=rows.map(row=>{
  const manifest:InputManifestV1={version:1,sources:"s",files:row.files,lockfiles:row.lock,generated:"",toolchain:"t",flags:""};
  const verdict=manifestAppliesV1(manifest,path=>row.live[path]??null,new Map(Object.entries(row.adopted)));
  return {publish:verdict.publish,changed:verdict.changed};
 });
 expect(mine).toEqual(rows.map(row=>({publish:row.publish,changed:row.changed})) as never);
 expect(other).toEqual(mine as never);
});

test("numeric, prototype and Unicode path names have the same canonical bytes as Python",()=>{
 const text=spawnSync("python3",["-I","-c","import json,sys; print(json.dumps(json.load(sys.stdin),sort_keys=True,ensure_ascii=False,separators=(',',':')),end='')"],{input:JSON.stringify(fixture.canonical),encoding:"utf8"});
 expect(text.status,text.stderr).toBe(0);
 const captured=manifestCaptureV1({...base,cut:new Map(Object.entries(fixture.canonical.files))});
 expect(manifestTextV1(captured)).toBe(text.stdout);
 expect(manifestKeyV1(captured)).toBe(createHash("sha256").update(text.stdout).digest("hex"));
});

test("the key is content addressed: key order and files order do not matter, any input changes it",()=>{
 const one=manifestCaptureV1({...base,cut:new Map([["a","1"],["b","2"]])}),two=manifestCaptureV1({...base,cut:new Map([["b","2"],["a","1"]])});
 expect(manifestKeyV1(one)).toBe(manifestKeyV1(two));
 for(const other of [{toolchain:"t2"},{flags:["--dev"]},{generated:"g"},{sources:"sha256:x"}])expect(manifestKeyV1(manifestCaptureV1({...base,...other,cut:new Map([["a","1"],["b","2"]])}))).not.toBe(manifestKeyV1(one));
 expect(manifestKeyV1(manifestCaptureV1({...base,cut:new Map([["a","1"],["b","3"]])}))).not.toBe(manifestKeyV1(one));
});

test("the used list narrows the manifest; an unused edit never makes a result stale",scratch(directory=>{
 put(directory,"a.ts","1");put(directory,"unused.ts","1");
 const manifest=manifestCaptureV1({...base,cut:cutOf(directory,["a.ts","unused.ts"]),used:["a.ts"]});
 put(directory,"unused.ts","2");
 expect(manifestAppliesV1(manifest,path=>hash(directory,path)).publish).toBe("current");
 put(directory,"a.ts","2");
 expect(manifestAppliesV1(manifest,path=>hash(directory,path))).toMatchObject({publish:"keep",changed:["a.ts"]});
}));

test("write and read round trip; the gate reads the environment and claims nothing without a manifest",scratch(directory=>{
 const live=join(directory,"live");put(live,"a.ts","1");
 const manifest=manifestCaptureV1({...base,cut:cutOf(live,["a.ts"])}),file=join(directory,"m","x.json"),key=manifestWriteV1(file,manifest);
 expect(manifestReadV1(file)).toEqual(manifest as never);
 const environment={...manifestEnvironmentV1(file,key),SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:live};
 expect(manifestGateV1(environment)).toMatchObject({publish:"current",key});
 put(live,"a.ts","2");
 expect(manifestGateV1(environment)).toMatchObject({publish:"keep",changed:["a.ts"]});
 expect(manifestGateV1({})).toBeUndefined();
 manifestWriteV1(file,manifestCaptureV1({...base,cut:new Map()}));
 expect(()=>manifestGateV1(environment)).toThrow();
 writeFileSync(file,"{broken");expect(()=>manifestGateV1(environment)).toThrow();
}));

test("live publication compares link identity and still checks selected link referents",scratch(directory=>{
 const live=join(directory,"live"),target=join(live,"target"),alias=join(live,"alias"),linkType=process.platform==="win32"?"junction":"dir";
 put(live,"target/input.txt","before");put(live,"another/input.txt","before");
 symlinkSync(target,alias,linkType);
 const files=cutOf(live,["target/input.txt","another/input.txt"]);
 const oracle=spawnSync("python3",["-I","-c","import os,sys; print('link:@root/'+os.path.relpath(os.readlink(sys.argv[1]),sys.argv[2]).replace(os.sep,'/'),end='')",alias,live],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 files.set("alias",oracle.stdout);
 const file=join(directory,"manifest.json"),key=manifestWriteV1(file,manifestCaptureV1({...base,cut:files}));
 const environment={...manifestEnvironmentV1(file,key),SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:live};
 const selected=(path:string)=>path==="alias";
 const gate=retainManifestGateV1(environment)!;
 expect(gate().changed).toEqual([]);
 put(live,"target/input.txt","edited");
 expect(gate(selected).changed).toEqual(["target/input.txt"]);
 put(live,"target/input.txt","before");rmSync(alias,{force:true,recursive:true});symlinkSync(join(live,"another"),alias,linkType);
 expect(gate(selected).changed).toEqual(["alias"]);
}));

test("publication observes newly selected names only inside the snapshot inventory",scratch(async directory=>{
 const live=join(directory,"live"),file=join(directory,"test.execution.json"),receiptFile=join(directory,"test.receipt.json"),row=fixture.membership;
 const source="sha256:"+createHash("sha256").update(row.before).digest("hex");
 const environment={SEMIO_SOURCE_SNAPSHOT:source,SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:live,SEMIO_SOURCE_SNAPSHOT_RECEIPT:receiptFile};
 put(live,row.before,"original");
 writeFileSync(receiptFile,JSON.stringify({version:1,digest:source,files:1,copied:0,removed:0,rounds:1,consistent:true,seconds:0,liveRoot:live,snapshotRoot:live,mode:"digest"}));
 const admitted=manifestCaptureV1({...base,sources:source,cut:cutOf(live,[row.before])});
 const bound={...environment,...manifestEnvironmentV1(file,manifestWriteV1(file,admitted))},gate=retainManifestGateV1(bound)!;
 const selected=(path:string)=>path.startsWith(row.selected)||path.endsWith("/package.json");
 for(const path of [row.added,row.excluded,row.unrelated,row.outside])put(live,path,"new");
 const membership=await snapshotPublicationMembershipV1(live,bound),paths=[...membership.paths];
 expect(Object.hasOwn(admitted.files,row.added)).toBe(false);
 expect(paths.sort()).toEqual([row.added,row.before,row.unrelated].sort());
 expect(gate(selected,undefined,{source,paths}).changed).toEqual([row.added]);
 expect(()=>gate(selected,undefined,{source:"foreign",paths})).toThrow("original-input-manifest-membership-required");
 await expect(snapshotPublicationMembershipV1(live,{...bound,SEMIO_SOURCE_SNAPSHOT_RECEIPT:file})).rejects.toThrow("original-publication-snapshot-receipt-required");
 await expect(snapshotPublicationMembershipV1(live,bound,AbortSignal.abort(Error("cancelled membership")))).rejects.toThrow("cancelled membership");
}));

test("a stale result is kept under its manifest key and the oldest keys beyond the declared count are dropped",scratch(directory=>{
 const kept=manifestKeepV1(directory,"k1","result.txt","out");
 expect(readFileSync(join(kept,"result.txt"),"utf8")).toBe("out");
 for(let index=0;index<205;index+=1)manifestKeepV1(directory,"k"+(index+2),"r","x");
 expect(existsSync(join(directory,"manifests","k1"))).toBe(false);
}));

const compile=(root:string):string|undefined=>{
 const provider=readFileSync(join(root,"provider.ts"),"utf8"),caller=readFileSync(join(root,"caller.ts"),"utf8");
 const arity=(text:string,pattern:RegExp)=>(pattern.exec(text)?.[1]??"").split(",").filter(part=>part.trim()).length;
 const given=arity(provider,/function f\(([^)]*)\)/),used=arity(caller,/f\(([^)]*)\)/);
 return given===used?undefined:`caller passes ${used} but provider takes ${given}`;
};
const freeze=(live:string,frozen:string,manifest:InputManifestV1)=>{for(const path of Object.keys(manifest.files))cpSync(join(live,path),join(frozen,path),{recursive:true});};

test("acceptance: provider and caller API change while an old build runs; both builds are coherent, the old result cannot publish as current",scratch(directory=>{
 const live=join(directory,"live"),paths=["provider.ts","caller.ts"];
 put(live,"provider.ts","export function f(a){}");put(live,"caller.ts","f(1)");
 const first=manifestCaptureV1({...base,cut:cutOf(live,paths)}),firstRoot=join(directory,"f1");freeze(live,firstRoot,first);
 const provider=readFileSync(join(live,"provider.ts"),"utf8");
 put(live,"provider.ts","export function f(a,b){}");
 const mixed=readFileSync(join(live,"caller.ts"),"utf8");put(live,"caller.ts","f(1,2)");
 expect(provider).toContain("f(a)");expect(mixed).toBe("f(1)");
 const reader=join(directory,"mixed");put(reader,"provider.ts",provider);put(reader,"caller.ts",readFileSync(join(live,"caller.ts"),"utf8"));
 expect(compile(reader)).toBe("caller passes 2 but provider takes 1");
 expect(compile(firstRoot)).toBeUndefined();
 const second=manifestCaptureV1({...base,cut:cutOf(live,paths)}),secondRoot=join(directory,"f2");freeze(live,secondRoot,second);
 expect(compile(secondRoot)).toBeUndefined();
 expect(manifestKeyV1(first)).not.toBe(manifestKeyV1(second));
 const now=(path:string)=>hash(live,path);
 expect(manifestAppliesV1(first,now)).toMatchObject({publish:"keep",changed:["caller.ts","provider.ts"]});
 expect(manifestAppliesV1(second,now).publish).toBe("current");
 const kept=manifestKeepV1(join(directory,"base"),manifestKeyV1(first),"result.txt","old build output");
 expect(readFileSync(join(kept,"result.txt"),"utf8")).toBe("old build output");
}));

test("the native manifest worker emits the canonical cut and the selected files while retaining every lock",scratch(directory=>{
 const protocol=JSON.parse(readFileSync(join(import.meta.dir,"../🧬️schema/🔣️.json"),"utf8")).definitions.Protocol.const;
 const cut=join(directory,"m");const hashes=new Map(Object.entries({...fixture.canonical.files,"nested/Cargo.lock":"lock"}));
 const entries=Object.fromEntries([...hashes].map(([path,value])=>[path,["physical",value]]));
 for(const used of [[],["2","missing","__proto__","2"]]){
  writeFileSync(cut,JSON.stringify({version:1,open:false,entries}));
  const request={version:1,cut,...base,used};
  const run=spawnSync(worker(),[protocol.argument],{input:JSON.stringify(request),encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  expect(run.stdout).toBe(protocol.ready+"\n"+manifestTextV1(manifestCaptureV1({...base,cut:hashes,used})));
 }
 const used=["2","missing","missing/Cargo.lock","__proto__"];
 const selected={version:1,...base,used,entries:manifestSelectedEntriesV1({hashes,lockfiles:new Map([["nested/Cargo.lock","lock"]])},used)};
 expect(Object.hasOwn(selected.entries,"missing/Cargo.lock")).toBe(false);
 const compact=spawnSync(worker(),[protocol.argument],{input:JSON.stringify(selected),encoding:"utf8"});
 expect(compact.status,compact.stderr).toBe(0);
 expect(compact.stdout).toBe(protocol.ready+"\n"+manifestTextV1(manifestCaptureV1({...base,cut:hashes,used:selected.used})));
 writeFileSync(cut,JSON.stringify({version:1,open:true,entries}));
 const refused=spawnSync(worker(),[protocol.argument],{input:JSON.stringify({version:1,cut,...base,used:[]}),encoding:"utf8"});
 expect(refused.status).not.toBe(0);expect(refused.stdout).toBe("");
}));


test("native manifest publication preserves the prior binding on refusal or cancellation",scratch(async directory=>{
 const cut=join(directory,"cut"),file=join(directory,"execution.json");
 const input={...base,cut,used:[]};
 writeFileSync(cut,JSON.stringify({version:1,open:false,entries:{"a":["physical","hash"]}}));
 const key=await writeNativeManifestV1(file,input,undefined,worker()),original=readFileSync(file);
 expect(key).toBe(createHash("sha256").update(original).digest("hex"));
 writeFileSync(cut,JSON.stringify({version:1,open:true,entries:{}}));
 expect(await writeNativeManifestV1(file,input,undefined,worker())).toBeUndefined();
 expect(readFileSync(file)).toEqual(original);
 await expect(writeNativeManifestV1(file,input,AbortSignal.abort(Error("cancel manifest")),worker())).rejects.toThrow("cancel manifest");
 expect(readFileSync(file)).toEqual(original);
}));
