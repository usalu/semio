/** 📸️ Contract: a checkout snapshot is ONE immutable source generation named after the digest of what it holds. A live edit during or after the capture never changes it, a build that runs inside it compiles exactly the captured bytes, and the digest equals an independent Python derivation from the same tree. */
import {afterAll,beforeAll,expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {chmodSync,closeSync,constants,copyFileSync,existsSync,statfsSync,lstatSync,mkdirSync,mkdtempSync,openSync,readFileSync,readdirSync,realpathSync,renameSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import {concurrentEditV1} from "../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {depInfoSourcesV1,usedRelativeV1} from "../../📋️used-record/🟦️.ts";
import {makeTestTreeWritableV1,testPythonV1} from "../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {registeredToolExecutableV1} from "../../../🧰️tools/🏃️run/🟦️.ts";
import {CheckoutRowTableV1} from "../📦️row-table/🟦️.ts";
import {readCheckoutSnapshotTableV1,captureCheckoutSnapshotV1,checkoutRowsDigestV1,checkoutRowsTextV1,compareUtf8PathsV1,checkoutSnapshotBaseV1,checkoutPidNamespaceV1,checkoutStageNameV1,checkoutSnapshotEnvironmentV1,checkoutSnapshotLiveTextV1,checkoutSnapshotOfV1,forgetCheckoutSnapshotStepV1,holdCheckoutSnapshotV1,checkoutSnapshotProtocolV1,checkoutSnapshotProvesV1,pruneCheckoutSnapshotsV1,readCheckoutSnapshotRowsV1,requireCheckoutSnapshotRootV1,verifyCheckoutSnapshotV1,type CheckoutRowV1,type CheckoutSnapshotRequestV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import canonical from "./canonical-order.json" with {type:"json"};
import warm from "./warm-reuse.json" with {type:"json"};
import exclusiveStage from "./exclusive-stage.json" with {type:"json"};
import topology from "./topology.json" with {type:"json"};
import retainedBunLock from "./retained-bun-lock.json" with {type:"json"};
import wideCapture from "./wide-capture.json" with {type:"json"};
import streamedRows from "./streamed-rows.json" with {type:"json"};

const python=testPythonV1(),protocol=checkoutSnapshotProtocolV1(),environment:Record<string,string>={SEMIO_LANGUAGE:"en"};
let sandbox="";
beforeAll(()=>{sandbox=realpathSync(mkdtempSync(join(tmpdir(),"cs-")));environment.SEMIO_LAND_CACHE=join(sandbox,"base");});
afterAll(()=>{makeTestTreeWritableV1(sandbox);rmSync(sandbox,{recursive:true,force:true});});

const quiet:NonNullable<CheckoutSnapshotRequestV1["observation"]>={now:()=>Date.now()+60_000,sleep:async()=>{},sleepSync:()=>{},onRetry:()=>{},onSettle:()=>{}};
let counter=0;
const fresh=(name:string):string=>{const directory=join(sandbox,name+String(counter++));mkdirSync(directory,{recursive:true});return directory;};
const write=(root:string,path:string,body:string|Uint8Array,executable=false):void=>{const file=join(root,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,body);if(executable&&process.platform!=="win32")chmodSync(file,0o755);};
const capture=(workspace:string,state:string,more:Partial<CheckoutSnapshotRequestV1>={})=>captureCheckoutSnapshotV1({workspace,state,environment,observation:quiet,retention:{minimumFreeBytes:0,retained:10},entries:readdirSync(workspace),...more});
const bytesOf=(row:{text?:string;base64?:string}):Uint8Array=>row.text!==undefined?Buffer.from(row.text,"utf8"):Buffer.from(row.base64!,"base64");

function fixtureTree(root:string):void{
 for(const row of fixture.tree.files)write(root,row.path,bytesOf(row),(row as {executable?:boolean}).executable===true);
 for(const link of fixture.tree.links)symlinkSync(link.target,join(root,link.path));
 for(const path of fixture.tree.excluded)write(root,path,"excluded\n");
}

const derive=`import hashlib,json,os,sys
root=sys.argv[1]
skip={".snapshot.json",".snapshot.rows"}
rows=[]
for base,dirs,names in os.walk(root):
    for n in names+[d for d in dirs if os.path.islink(os.path.join(base,d))]:
        p=os.path.join(base,n)
        rel=os.path.relpath(p,root).replace(os.sep,"/")
        if rel in skip: continue
        if os.path.islink(p):
            rows.append((rel.encode(),"l\\t%s\\t%s\\n"%(rel,os.readlink(p))))
        else:
            h=hashlib.sha256(open(p,"rb").read()).hexdigest()
            x="x" if os.access(p,os.X_OK) and os.name!="nt" else "-"
            rows.append((rel.encode(),"f\\t%s\\t%s\\t%s\\n"%(rel,h,x)))
rows.sort(key=lambda r:r[0])
text="".join(r[1] for r in rows)
print(json.dumps({"digest":hashlib.sha256(text.encode()).hexdigest(),"text":text}))
`;
const independent=(root:string):{digest:string;text:string}=>JSON.parse(Bun.spawnSync([python!,"-I","-c",derive,root]).stdout.toString());

const physicalObserver=(root:string)=>({maximumFiles:2,async read(paths:readonly string[],signal:AbortSignal){
 return paths.map(path=>{
  signal.throwIfAborted();
  const file=join(root,path),info=lstatSync(file);
  return {sha256:createHash("sha256").update(readFileSync(file)).digest("hex"),executable:process.platform!=="win32"&&(info.mode&0o111)!==0};
 });
}});

test("warm reuse matches an independent seal and falls back for distinct source and selection mutations",async()=>{
 for(const vector of warm.mutations){
  if(vector.kind==="executable"&&process.platform==="win32")continue;
  const live=fresh("warm"),state=fresh("state"),entries=["src","dist"],options={entries,omitGeneratedOutputs:true,settle:false as const,fileObserver:physicalObserver};
  write(live,warm.entry,warm.startingBytes);
  mkdirSync(join(live,"dist"));
  symlinkSync(warm.linkTarget,join(live,warm.link));
  const before=await capture(live,state,options);
  if(vector.kind==="bytes")write(live,warm.entry,warm.replacementBytes);
  if(vector.kind==="executable")chmodSync(join(live,warm.entry),0o755);
  if(vector.kind==="new-file")write(live,"src/new","new");
  if(vector.kind==="omission")rmSync(join(live,warm.entry));
  if(vector.kind==="link"){rmSync(join(live,warm.link));symlinkSync(warm.changedTarget,join(live,warm.link));}
  if(vector.kind==="selection")entries.push("absent");
  if(vector.kind==="excluded-link")symlinkSync("../src/main",join(live,warm.generatedLink));
  if(vector.kind==="empty-directory")mkdirSync(join(live,"src","empty"));
  if(vector.kind==="retained-extra")write(before.root,"undocumented","extra");
  rmSync(join(checkoutSnapshotBaseV1(live,environment),protocol.holdersName),{recursive:true,force:true});
  const after=await capture(live,state,options);
  expect([vector.kind,after.attempts!==0,after.digest===before.digest]).toEqual([vector.kind,vector.copy,vector.sameDigest]);
  expect(independent(after.root).digest).toBe(after.digest);
  if(vector.kind==="empty-directory")expect(lstatSync(join(after.root,"src","empty")).isDirectory()).toBe(true);
  const stable=await capture(live,state,options);
  expect([stable.root,stable.attempts],vector.kind).toEqual([after.root,0]);
 }
});

test("warm verification and actual retirement cannot cross; cancellation leaves no new cut",async()=>{
 const live=fresh("warm-race"),state=fresh("state");
 write(live,warm.entry,warm.startingBytes);
 const first=await capture(live,state,{settle:false,fileObserver:physicalObserver});
 rmSync(join(checkoutSnapshotBaseV1(live,environment),protocol.holdersName),{recursive:true,force:true});
 let pruned=false;
 const during=await capture(live,state,{settle:false,fileObserver:root=>({maximumFiles:2,async read(paths,signal){
  if(!pruned){
   pruned=true;
   const child=Bun.spawn([process.execPath,fileURLToPath(new URL("./prune-probe.ts",import.meta.url)),live,state],{cwd:live,env:{...process.env,...environment},stdout:"pipe",stderr:"pipe"});
   const [status,out,err]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
   expect(status,err).toBe(0);
   expect(JSON.parse(out)).toEqual([]);
   expect(existsSync(first.root)).toBe(true);
  }
  return physicalObserver(root).read(paths,signal);
 }})});
 expect([pruned,during.attempts]).toEqual([true,0]);
 const stop=new AbortController();
 await expect(capture(live,state,{settle:false,signal:stop.signal,fileObserver:()=>({maximumFiles:1,async read(){
  stop.abort(Error("stop warm observation"));
  throw stop.signal.reason;
 }})})).rejects.toThrow("stop warm observation");
 expect(readdirSync(checkoutSnapshotBaseV1(live,environment)).filter(name=>name.startsWith(".t"))).toEqual([]);
});

test("same-size live edits with mtime restored after their hashes were read force a new capture",async()=>{
 const live=fresh("observed-churn"),state=fresh("state");
 write(live,warm.entry,warm.startingBytes);
 const member=join(live,warm.entry),time=new Date("2020-03-04T05:06:07Z");
 utimesSync(member,time,time);
 const initial=lstatSync(member,{bigint:true});
 const first=await capture(live,state,{settle:false,fileObserver:physicalObserver});
 let releaseLive!:()=>void;
 const liveObserved=new Promise<void>(resolve=>{releaseLive=resolve;});
 let edited=false;
 const after=await capture(live,state,{settle:false,fileObserver:root=>({maximumFiles:2,async read(paths,signal){
  if(root===first.root&&!edited){
   await liveObserved;
   edited=true;
   write(live,warm.entry,warm.replacementBytes);
   utimesSync(member,time,time);
   const current=lstatSync(member,{bigint:true});
   expect([current.size,current.mtimeNs]).toEqual([initial.size,initial.mtimeNs]);
   expect(current.ctimeNs).not.toBe(initial.ctimeNs);
  }
  const result=await physicalObserver(root).read(paths,signal);
  if(root===live)releaseLive();
  return result;
 }})});
 expect([edited,after.attempts>0,after.digest===first.digest]).toEqual([true,true,false]);
 expect(independent(after.root).digest).toBe(after.digest);
 expect(readFileSync(join(first.root,warm.entry),"utf8")).toBe(warm.startingBytes);
 expect(readFileSync(join(after.root,warm.entry),"utf8")).toBe(warm.replacementBytes);
});

test("the protocol is closed under its schema and every text exists in both languages with the same placeholders",()=>{
 const ajv=new Ajv({strict:false}),row=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Row"}),receipt=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Receipt"});
 expect(row({kind:"file",path:"a",sha256:"0".repeat(64),bytes:1,executable:false})).toBe(true);
 expect(row({kind:"link",path:"a",target:"b"})).toBe(true);
 expect(row({kind:"file",path:"a",sha256:"zz",bytes:1,executable:false})).toBe(false);
 expect(receipt({version:1,origin:"/o",digest:"0".repeat(64),files:1,links:0,bytes:2})).toBe(true);
 const placeholders=(text:string)=>[...text.matchAll(/\{([a-z]+)\}/gu)].map(match=>match[1]).sort();
 expect(Object.keys(protocol.texts).sort()).toEqual(["de","en"]);
 for(const key of Object.keys(protocol.texts.en) as (keyof typeof protocol.texts.en)[])expect(placeholders(protocol.texts.de[key])).toEqual(placeholders(protocol.texts.en[key]));
 expect(protocol.idCharacters).toBeGreaterThanOrEqual(8);
 expect(protocol.maximumRootCharacters).toBeLessThanOrEqual(256);
 for(const name of [...protocol.excludeRootEntries,...protocol.excludeEverywhere,...protocol.linkEverywhere])expect(name.includes("/")).toBe(false);
});

test("the language-agnostic fixture yields its recorded rows, digest and id, and Python derives the same digest from the snapshot on disk",async()=>{
 const live=fresh("fixture"),state=fresh("state");
 fixtureTree(live);
 const snapshot=await capture(live,state);
 const expected=fixture.expected;
 const rows:CheckoutRowV1[]=[...(await readCheckoutSnapshotTableV1(snapshot.root)).rows()];
 expect(rows.filter(row=>row.kind==="file").map(row=>row.path)).toEqual(expect.arrayContaining(fixture.tree.files.map(row=>row.path)));
 for(const path of fixture.tree.excluded)expect(rows.some(row=>row.path===path||row.path.startsWith(path.split("/")[0]+"/"))).toBe(false);
 if(process.platform!=="win32"){
  expect(checkoutRowsTextV1(rows)).toBe(expected.text);
  expect(snapshot.digest).toBe(expected.digest);
  expect(snapshot.id).toBe(expected.id);
 }
 expect(snapshot.files).toBe(expected.files);
 expect(snapshot.links).toBe(expected.links);
 expect(snapshot.bytes).toBe(expected.bytes);
 expect(snapshot.root).toBe(join(checkoutSnapshotBaseV1(live,environment),snapshot.id));
 expect(snapshot.root.length).toBeLessThanOrEqual(protocol.maximumRootCharacters);
 expect(checkoutRowsDigestV1(rows)).toBe(snapshot.digest);
 expect(await requireCheckoutSnapshotRootV1(snapshot.root,live,environment)).toEqual({digest:snapshot.digest,files:snapshot.files,bytes:snapshot.bytes});
 for(const row of fixture.tree.files)expect(readFileSync(join(snapshot.root,row.path))).toEqual(Buffer.from(bytesOf(row)));
 expect(lstatSync(join(snapshot.root,"alias.txt")).isSymbolicLink()).toBe(true);
 if(process.platform!=="win32")for(const row of fixture.tree.files)expect(lstatSync(join(snapshot.root,row.path)).mode&0o222).toBe(0);
 if(python){const answer=independent(snapshot.root);expect(answer.digest).toBe(snapshot.digest);expect(answer.text).toBe(checkoutRowsTextV1(rows));}
 expect(readdirSync(checkoutSnapshotBaseV1(live,environment)).filter(name=>!name.startsWith(".")).sort()).toEqual([snapshot.id]);
 expect(JSON.parse(readFileSync(join(snapshot.root,protocol.receiptName),"utf8"))).toEqual({version:1,origin:live,digest:snapshot.digest,files:snapshot.files,links:snapshot.links,bytes:snapshot.bytes,selection:{entries:readdirSync(live).sort(),omitGeneratedOutputs:false}});
});

test("canonical rows use UTF-8 order across combining forms, BMP and supplementary characters",async()=>{
 const sha256="0".repeat(64),rows=Object.freeze(canonical.paths.map(path=>({kind:"file",path,sha256,bytes:0,executable:false} as const)));
 expect(checkoutRowsTextV1(rows)).toBe(canonical.order.map(path=>"f\t"+path+"\t"+sha256+"\t-\n").join(""));
 expect(rows.map(row=>row.path)).toEqual(canonical.paths);
 const live=fresh("canonical"),state=fresh("state");
 for(const path of canonical.capturePaths)write(live,path,path);
 const snapshot=await capture(live,state);
 expect((await readCheckoutSnapshotTableV1(snapshot.root)).rows().map(row=>row.path)).toEqual(canonical.captureOrder);
 expect(readFileSync(join(snapshot.root,protocol.rowsName),"utf8")).toBe(checkoutRowsTextV1((await readCheckoutSnapshotTableV1(snapshot.root)).rows()));
 if(python)expect(independent(snapshot.root).digest).toBe(snapshot.digest);
});

test("files a build leaves in the declared excluded entries of a snapshot are outside the closure, while an undeclared extra file still counts",async()=>{
 const live=fresh("excluded"),state=fresh("state");
 fixtureTree(live);
 const snapshot=await capture(live,state);
 const cache=schema.definitions.Protocol.const.excludeRootEntries.find(name=>name===".cache")!,everywhere=schema.definitions.Protocol.const.excludeEverywhere.find(name=>name==="target")!;
 write(snapshot.root,join(cache,"b/l/m/data/runtime.sqlite"),"runtime");
 write(snapshot.root,join("ab",everywhere,"out.bin"),"output");
 expect(await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true})).toEqual({ok:true,digest:snapshot.digest,changed:[],extra:[]});
 write(snapshot.root,"undeclared.txt","extra");
 expect(await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true})).toMatchObject({ok:true,changed:[],extra:["undeclared.txt"]});
});

test("live edits, deletions and additions after the capture leave the snapshot byte-identical and verifiable; an unchanged tree reuses it, a changed tree gets a new one",async()=>{
 const live=fresh("after"),state=fresh("state");
 fixtureTree(live);
 const first=await capture(live,state);
 write(live,"data/ü.txt","edited\n");rmSync(join(live,"ab/c.txt"));write(live,"added.txt","new\n");
 const proof=await verifyCheckoutSnapshotV1(first.root);
 expect(proof).toEqual({ok:true,digest:first.digest,changed:[],extra:[]});
 expect(readFileSync(join(first.root,"data/ü.txt"),"utf8")).toBe("grüezi\n");
 expect(existsSync(join(first.root,"ab/c.txt"))).toBe(true);
 expect(existsSync(join(first.root,"added.txt"))).toBe(false);
 const second=await capture(live,state);
 expect(second.digest).not.toBe(first.digest);expect(second.reused).toBe(false);
 expect(readFileSync(join(second.root,"data/ü.txt"),"utf8")).toBe("edited\n");
 const again=await capture(live,state);
 expect(again.root).toBe(second.root);expect(again.reused).toBe(true);expect(again.digest).toBe(second.digest);
 expect((await verifyCheckoutSnapshotV1(first.root)).ok).toBe(true);
 chmodSync(join(first.root,"z.bin"),0o644);
 writeFileSync(join(first.root,"z.bin"),"tampered");
 const tampered=await verifyCheckoutSnapshotV1(first.root);
 expect(tampered.ok).toBe(false);expect(tampered.changed).toEqual(["z.bin"]);
});

test("a file edited or deleted while the capture runs is observed again and the snapshot holds the final state of the tree",async()=>{
 const live=fresh("during"),state=fresh("state");
 fixtureTree(live);
 let edited=false,deleted=false;
 const snapshot=await capture(live,state,{afterCopy:async path=>{
  const relativePath=path.split(sep).join("/");
  if(!edited&&relativePath.endsWith("data/ü.txt")){edited=true;write(live,"data/ü.txt","during\n");}
  if(!deleted&&relativePath.endsWith("ab/c.txt")){deleted=true;rmSync(path);}
 }});
 expect([edited,deleted]).toEqual([true,true]);
 expect(readFileSync(join(snapshot.root,"data/ü.txt"),"utf8")).toBe("during\n");
 expect(existsSync(join(snapshot.root,"ab/c.txt"))).toBe(false);
 expect((await readCheckoutSnapshotTableV1(snapshot.root)).rows().some(row=>row.path==="ab/c.txt")).toBe(false);
 expect((await verifyCheckoutSnapshotV1(snapshot.root)).ok).toBe(true);
 expect(independent(snapshot.root).digest).toBe(snapshot.digest);
});

test("a cancelled capture rejects and leaves no directory behind",async()=>{
 const live=fresh("cancel"),state=fresh("state"),controller=new AbortController();
 fixtureTree(live);
 await expect(capture(live,state,{signal:controller.signal,afterCopy:()=>{controller.abort(Error("stop"));}})).rejects.toThrow("stop");
 expect(readdirSync(checkoutSnapshotBaseV1(live,environment))).toEqual([]);
});

test("node_modules stay links to the live packages, the state directory is never copied and the environment names the root and the live state",async()=>{
 const live=fresh("links"),state=join(fresh("outer"),"machine");
 write(live,"src/a.rs","a\n");write(live,"pkg/node_modules/dep/index.js","x\n");symlinkSync(join(live,"pkg","node_modules"),join(live,"node_modules"));
 mkdirSync(join(live,"sub"));symlinkSync("/nonexistent/installed",join(live,"sub","node_modules"));
 const snapshot=await capture(live,join(live,".cache-state"));
 const links=(await readCheckoutSnapshotTableV1(snapshot.root)).rows().filter(row=>row.kind==="link").map(row=>row.path).sort();
 expect(links).toEqual(["node_modules","pkg/node_modules","sub/node_modules"]);
 expect(existsSync(join(snapshot.root,".cache-state","s"))).toBe(false);
 expect(existsSync(join(snapshot.root,"pkg","node_modules","dep","index.js"))).toBe(true);
 const names=protocol.environment,variables=checkoutSnapshotEnvironmentV1({...snapshot,state});
 expect(variables[names.root]).toBe(snapshot.root);expect(variables[names.state]).toBe(state);expect(variables[names.origin]).toBe(live);expect(variables[names.digest]).toBe(snapshot.digest);
 expect(checkoutSnapshotLiveTextV1("error at "+snapshot.root+"/src/a.rs:1",snapshot)).toBe("error at "+live+"/src/a.rs:1");
});

test("a root longer than the declared maximum is refused in both languages",async()=>{
 const live=fresh("long"),state=fresh("state"),long={...environment,SEMIO_LAND_CACHE:join(fresh("deep"),"x".repeat(protocol.maximumRootCharacters))};
 write(live,"a","a");
 {
  await expect(capture(live,state,{environment:long})).rejects.toThrow(/characters/u);
  await expect(capture(live,state,{environment:{...long,SEMIO_LANGUAGE:"de"}})).rejects.toThrow(/Zeichen/u);
 }
});


test("the default snapshot captures and seals the authored Bun lock",async()=>{
 expect(new Ajv().validate({type:"object",additionalProperties:false,required:["version","lock","changed"],properties:{version:{const:1},lock:{type:"string"},changed:{type:"string"}}},retainedBunLock)).toBe(true);
 const live=fresh("bun-lock"),state=fresh("state");write(live,"package.json","{}\n");write(live,"bun.lock",retainedBunLock.lock);const snapshot=await captureCheckoutSnapshotV1({workspace:live,state,environment,observation:quiet,retention:{minimumFreeBytes:0}}),rows=await readCheckoutSnapshotRowsV1(snapshot.root);
 expect(readFileSync(join(snapshot.root,"bun.lock"),"utf8")).toBe(retainedBunLock.lock);expect(rows.get("bun.lock")).toBe(createHash("sha256").update(retainedBunLock.lock).digest("hex"));expect(independent(snapshot.root).digest).toBe(snapshot.digest);write(live,"bun.lock",retainedBunLock.changed);expect(readFileSync(join(snapshot.root,"bun.lock"),"utf8")).toBe(retainedBunLock.lock);const changed=await captureCheckoutSnapshotV1({workspace:live,state,environment,observation:quiet,retention:{minimumFreeBytes:0}});expect(changed.digest).not.toBe(snapshot.digest);
});

test("only the declared closure of root entries is captured by default",async()=>{
 const live=fresh("closure"),state=fresh("state");
 write(live,"Cargo.toml","[workspace]\n");write(live,protocol.closureRootEntries[0]!+"/a.rs","a");write(live,"♻️other/b.txt","b");
 const snapshot=await captureCheckoutSnapshotV1({workspace:live,state,environment,observation:quiet,retention:{minimumFreeBytes:0}});
 expect((await readCheckoutSnapshotTableV1(snapshot.root)).rows().map(row=>row.path)).toEqual(["Cargo.toml",protocol.closureRootEntries[0]+"/a.rs"].sort((left,right)=>Buffer.compare(Buffer.from(left),Buffer.from(right))));
});

test("a snapshot a live process holds is never removed, whatever the cap or the free floor says; a dead holder protects nothing",async()=>{
 const live=fresh("hold"),state=fresh("state"),ids:string[]=[];
 for(let step=0;step<3;step++){write(live,"a.txt","v"+step);const snapshot=await capture(live,state);ids.push(snapshot.id);const used=new Date(Date.now()-(3-step)*60_000);utimesSync(join(snapshot.root,protocol.receiptName),used,used);}
 const base=checkoutSnapshotBaseV1(live,environment);
 rmSync(join(base,protocol.holdersName),{recursive:true,force:true});
 await holdCheckoutSnapshotV1(live,ids[0]!,environment,process.pid);
 const removed=await pruneCheckoutSnapshotsV1({workspace:live,state,environment,retained:0,maximumTotalBytes:0,minimumFreeBytes:Number.MAX_SAFE_INTEGER,free:()=>0});
 expect([...removed].sort()).toEqual([ids[1]!,ids[2]!].sort());
 expect(readdirSync(base).filter(name=>!name.startsWith("."))).toEqual([ids[0]!]);
 const holders=join(base,protocol.holdersName,ids[0]!);
 writeFileSync(join(holders,"2147483646"),"");
 await pruneCheckoutSnapshotsV1({workspace:live,state,environment});
 expect(readdirSync(holders)).toEqual([String(process.pid)]);
});

test("the free-space floor and the byte cap remove unprotected snapshots oldest first, with no age protection",async()=>{
 const live=fresh("floor"),state=fresh("state"),ids:string[]=[];
 for(let step=0;step<4;step++){write(live,"a.txt","v"+step);const snapshot=await captureCheckoutSnapshotV1({workspace:live,state,environment,observation:quiet,retention:{minimumFreeBytes:0,retained:10},entries:["a.txt"]});ids.push(snapshot.id);const used=new Date(Date.now()-(4-step)*60_000);utimesSync(join(snapshot.root,protocol.receiptName),used,used);rmSync(join(checkoutSnapshotBaseV1(live,environment),protocol.holdersName),{recursive:true,force:true});}
 const readings=[0,50,200];
 const removed=await pruneCheckoutSnapshotsV1({workspace:live,state,environment,retained:10,maximumTotalBytes:Number.MAX_SAFE_INTEGER,minimumFreeBytes:100,free:()=>readings.shift()!});
 expect(removed).toEqual([ids[0]!,ids[1]!]);
 expect(readdirSync(checkoutSnapshotBaseV1(live,environment)).filter(name=>!name.startsWith(".")).sort()).toEqual([ids[2]!,ids[3]!].sort());
 const capped=await pruneCheckoutSnapshotsV1({workspace:live,state,environment,retained:10,maximumTotalBytes:1,minimumFreeBytes:0,free:()=>Number.MAX_SAFE_INTEGER});
 expect(capped).toEqual([ids[2]!,ids[3]!]);
});

test("a dead capture's stage directory is removed, a live one is kept",async()=>{
 const live=fresh("stage"),state=fresh("state"),base=checkoutSnapshotBaseV1(live,environment);
 const namespace=checkoutPidNamespaceV1(),dead=checkoutStageNameV1(2147483646,"abcdef12",namespace,process.platform),held=checkoutStageNameV1(process.pid,"abcdef13",namespace,process.platform),legacy=".t2147483646-abcdef14";
 for(const name of new Set([dead,held,legacy,".told-legacy"]))mkdirSync(join(base,name),{recursive:true});
 await pruneCheckoutSnapshotsV1({workspace:live,state,environment});
 const expected=[held,".told-legacy",...(process.platform==="linux"?[legacy,...namespace===undefined?[dead]:[]]:[])];
 expect(readdirSync(base).sort()).toEqual([...new Set(expected)].sort());
});

test("a named step reuses its snapshot only for the live owner that recorded it, until it is forgotten or a fresh one is demanded",async()=>{
 const live=fresh("step"),state=fresh("state"),owner=process.pid;
 write(live,"a.txt","one");
 const first=await capture(live,state,{step:"queue:x",owner});
 write(live,"a.txt","two");
 const again=await capture(live,state,{step:"queue:x",owner});
 expect([again.root,again.reused,again.attempts,again.digest]).toEqual([first.root,true,0,first.digest]);
 const fresher=await capture(live,state,{step:"queue:x",owner,fresh:true});
 expect(fresher.digest).not.toBe(first.digest);
 expect((await capture(live,state,{step:"queue:x",owner})).root).toBe(fresher.root);
 await forgetCheckoutSnapshotStepV1(live,"queue:x",environment);
 write(live,"a.txt","three");
 expect((await capture(live,state,{step:"queue:x",owner})).digest).not.toBe(fresher.digest);
});

test("a reused PID cannot reuse the previous checkout step",async()=>{
 const live=fresh("reused-owner"),state=fresh("state"),owner=process.pid,witness=fixture.reusedOwner;
 write(live,witness.path,witness.before);
 const first=await capture(live,state,{step:"reused",owner});
 const file=join(checkoutSnapshotBaseV1(live,environment),protocol.stepPrefix+"reused");
 const record=JSON.parse(readFileSync(file,"utf8")) as {id:string;owner:number;ownerStartMs?:number};
 writeFileSync(file,JSON.stringify({...record,ownerStartMs:witness.previousStartMs}));
 write(live,witness.path,witness.after);
 const next=await capture(live,state,{step:"reused",owner});
 expect(next.digest).not.toBe(first.digest);
 expect(next.reused).toBe(false);
 const current=JSON.parse(readFileSync(file,"utf8")) as {id:string;ownerStartMs:number};
 expect(current.id).toBe(next.id);
 expect(current.ownerStartMs).toBeGreaterThan(witness.previousStartMs);
 const validates=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/StepRecord"});
 expect(validates(current)).toBe(true);
 expect(validates({id:current.id,owner})).toBe(false);
 if(python)expect(independent(next.root).digest).toBe(next.digest);
});

test("a step mapping never outlives its owner or crosses owners, and a step without an owner is never reused",async()=>{
 const live=fresh("owner"),state=fresh("state"),base=checkoutSnapshotBaseV1(live,environment);
 write(live,"a.txt","one");
 const first=await capture(live,state,{step:"s",owner:process.pid});
 write(live,"a.txt","two");
 expect((await capture(live,state,{step:"s"})).digest).not.toBe(first.digest);
 expect((await capture(live,state,{step:"s",owner:process.ppid})).digest).not.toBe(first.digest);
 const dead=2147483646;
 write(live,"a.txt","three");
 const recorded=await capture(live,state,{step:"s",owner:process.pid});
 const file=join(base,protocol.stepPrefix+"s");
 writeFileSync(file,JSON.stringify({id:recorded.id,owner:dead}));
 write(live,"a.txt","four");
 expect((await capture(live,state,{step:"s",owner:process.pid})).digest).not.toBe(recorded.digest);
 writeFileSync(join(base,protocol.stepPrefix+"gone"),JSON.stringify({id:recorded.id,owner:dead}));
 writeFileSync(join(base,protocol.stepPrefix+"legacy"),recorded.id);
 writeFileSync(join(base,protocol.stepPrefix+"mine"),JSON.stringify({id:recorded.id,owner:process.pid}));
 await pruneCheckoutSnapshotsV1({workspace:live,state,environment,retained:10,minimumFreeBytes:0,maximumTotalBytes:Number.MAX_SAFE_INTEGER});
 expect(readdirSync(base).filter(name=>name.startsWith(protocol.stepPrefix)).sort()).toEqual([protocol.stepPrefix+"mine",protocol.stepPrefix+"s"].sort());
});

test.skipIf(process.platform==="win32")("capturing a large file does not grow the disk where the filesystem clones (APFS, btrfs, xfs)",async()=>{
 const live=fresh("clone"),state=fresh("state"),probe=join(live,"probe");
 const bytes=256*1048576,block=Buffer.alloc(1048576,7),file=openSync(probe,"wx");
 try{for(let offset=0;offset<bytes;offset+=block.length)writeFileSync(file,block);}
 finally{closeSync(file);}
 try{copyFileSync(probe,probe+".c",constants.COPYFILE_FICLONE_FORCE);rmSync(probe+".c");}catch{return;}
 const free=():number=>{const row=statfsSync(live);return Number(row.bavail)*Number(row.bsize);};
 {
  let least=Number.POSITIVE_INFINITY;
  for(let attempt=0;attempt<3&&least>64*1048576;attempt++){
   const before=free();
   const snapshot=await capture(live,fresh("state"),{entries:["probe"]});
   least=Math.min(least,before-free());
   expect(lstatSync(join(snapshot.root,"probe")).size).toBe(bytes);
  }
  expect(least).toBeLessThan(64*1048576);
 }
},60_000);

test("a build inside the snapshot compiles the captured bytes although the live sources are rewritten mid-build, and the sources it consumed are exactly the snapshot rows",async()=>{
 const cargo=registeredToolExecutableV1("cargo"),live=fresh("cargo"),state=fresh("state"),signals=fresh("signals"),started=join(signals,"started"),release=join(signals,"release");
 write(live,"Cargo.toml",'[package]\nname="snap"\nversion="0.1.0"\nedition="2021"\nbuild="build.rs"\n[[bin]]\nname="snap"\npath="🧩️é/main.rs"\n[workspace]\n');
 write(live,"build.rs",'fn main(){let s=std::env::var("SNAP_STARTED").unwrap();let r=std::env::var("SNAP_RELEASE").unwrap();std::fs::write(&s,"1").unwrap();for _ in 0..600{if std::path::Path::new(&r).exists(){break;}std::thread::sleep(std::time::Duration::from_millis(50));}println!("cargo::rerun-if-env-changed=SNAP_STARTED");}\n');
 write(live,"🧩️é/main.rs",'mod part;\nfn main(){print!("{}|{}",part::NAME,include_str!("../data/ü.txt"));}\n');
 write(live,"🧩️é/part.rs",'pub const NAME:&str="original";\n');
 write(live,"data/ü.txt","grüezi");
 const run=(args:string[],cwd:string,extra:Record<string,string>={})=>new Promise<{status:number|null;stdout:string;stderr:string}>(resolve=>{
  const child=spawn(cargo,args,{cwd,env:{...process.env,CARGO_BUILD_RUSTC:"rustc",CARGO_BUILD_RUSTC_WRAPPER:"",CARGO_BUILD_BUILD_DIR:args.includes("--target-dir")?args[args.indexOf("--target-dir")+1]!:join(sandbox,"gen"+counter++),...extra}});let stdout="",stderr="";
  child.stdout.on("data",chunk=>{stdout+=chunk;});child.stderr.on("data",chunk=>{stderr+=chunk;});child.on("close",status=>resolve({status,stdout,stderr}));
 });
 const lock=await run(["generate-lockfile","--offline"],live);
 expect(lock.status,lock.stderr).toBe(0);
 writeFileSync(join(signals,"o-release"),"1");
 const oracle=await run(["run","--locked","--offline","--quiet","--target-dir",join(sandbox,"oracle"+counter++)],live,{SNAP_STARTED:join(signals,"o-started"),SNAP_RELEASE:join(signals,"o-release")});
 expect(oracle.status,oracle.stderr+oracle.stdout).toBe(0);
 expect(oracle.stdout).toBe("original|grüezi");
 const snapshot=await capture(live,state),target=join(sandbox,"target"+counter++);
 const building=run(["build","--locked","--offline","--quiet","--target-dir",target],snapshot.root,{SNAP_STARTED:started,SNAP_RELEASE:release});
 for(let waited=0;!existsSync(started)&&waited<600;waited++)await new Promise(resolve=>setTimeout(resolve,50));
 expect(existsSync(started)).toBe(true);
 write(live,"🧩️é/part.rs",'pub const NAME:&str="edited";\n');write(live,"data/ü.txt","tschüss");write(live,"🧩️é/main.rs",'fn main(){print!("rewritten");}\n');
 writeFileSync(release,"1");
 const built=await building;
 expect(built.status,built.stderr).toBe(0);
 const executable=join(target,"debug","snap"+(process.platform==="win32"?".exe":"")),ran=Bun.spawnSync([executable]);
 expect(ran.stdout.toString()).toBe(oracle.stdout);
 const depinfo=readFileSync(join(target,"debug","snap.d"),"utf8"),consumed=new Set<string>();
 for(const path of depInfoSourcesV1(depinfo)){
  const source=usedRelativeV1(snapshot.root,resolve(snapshot.root,path));
  if(source!==undefined)consumed.add(source);
 }
 expect([...consumed].sort()).toEqual(["build.rs","data/ü.txt","🧩️é/main.rs","🧩️é/part.rs"].sort());
 const rows=await readCheckoutSnapshotRowsV1(snapshot.root),sources=[...consumed].map(path=>[path,rows.get(path)!] as const);
 const proof=await checkoutSnapshotProvesV1(snapshot.root,sources);
 expect(proof).toEqual({proved:4,missing:[],differing:[]});
 expect((await checkoutSnapshotProvesV1(snapshot.root,[["🧩️é/part.rs","0".repeat(64)]])).differing).toEqual(["🧩️é/part.rs"]);
 expect((await verifyCheckoutSnapshotV1(snapshot.root)).changed).toEqual([]);
 const after=await capture(live,state);
 expect(after.digest).not.toBe(snapshot.digest);
},180_000);

test("generations below the retired location of the machine state are retired by the same prune and a held one stays",async()=>{
 const live=fresh("retired"),state=fresh("state"),legacy=join(state,protocol.retiredDirectories[0]!),old="0123456789ab",held="ba9876543210";
 for(const id of [old,held])write(join(legacy,id),"a.txt","a");
 write(join(legacy,protocol.holdersName,held),String(process.pid),"");
 const removed=await pruneCheckoutSnapshotsV1({workspace:live,state,environment,minimumFreeBytes:0});
 expect(removed).toEqual([old]);expect(existsSync(join(legacy,old))).toBe(false);expect(existsSync(join(legacy,held))).toBe(true);
 const current=checkoutSnapshotBaseV1(live,environment);
 expect(protocol.directory).toBe("c");expect(current.endsWith(sep+protocol.directory)).toBe(true);expect(current).not.toBe(legacy);
});

test("a directory is a snapshot of a workspace by its place alone",()=>{
 const origin=fresh("place"),other=fresh("other"),base=checkoutSnapshotBaseV1(origin,environment),valid=join(base,"0123456789ab");
 expect(checkoutSnapshotOfV1(valid,origin,environment)).toBe(true);
 expect(checkoutSnapshotOfV1(join(valid,"sub"),origin,environment)).toBe(false);
 expect(checkoutSnapshotOfV1(join(base,"xyz"),origin,environment)).toBe(false);
 expect(checkoutSnapshotOfV1(join(checkoutSnapshotBaseV1(other,environment),"0123456789ab"),origin,environment)).toBe(false);
 expect(checkoutSnapshotOfV1(origin,origin,environment)).toBe(false);
});



const topologyOracle = `import json,os,sys
root=sys.argv[1]
result=[]
for base,dirs,files in os.walk(root,followlinks=False):
 for name in sorted(dirs):
  path=os.path.join(base,name)
  result.append(os.path.relpath(path,root).replace(os.sep,"/")+("" if os.path.islink(path) else "/"))
 for name in sorted(files):
  path=os.path.relpath(os.path.join(base,name),root).replace(os.sep,"/")
  if path not in (".snapshot.json",".snapshot.rows"):result.append(path)
print(json.dumps(sorted(result)))`;
const physicalRoster=(root:string):string[]=>{const out=Bun.spawnSync([python!,"-I","-c",topologyOracle,root]);expect(out.exitCode,out.stderr.toString()).toBe(0);return JSON.parse(out.stdout.toString());};

test("the topology transition fixture obeys its independent schema",()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/TopologyFixture"});
 expect(validate(topology),JSON.stringify(validate.errors)).toBe(true);
});

for(const row of topology)test.skipIf(!python)("checkout topology converges: "+row.id,async()=>{
 const live=fresh("topology"),state=fresh("state"),target=fresh("target");let trigger:string,changed=false,quietSleeps=0,retries=0;
 write(target,"sentinel","untouched");
 if(row.mutation==="root-appearance"){write(live,"anchor","anchor");trigger=join(live,"anchor");}
 else if(row.mutation==="directory-to-file"||row.mutation==="remove-directory"){write(live,"tree/swap/child","old");trigger=join(live,"tree/swap/child");}
 else if(row.mutation==="link-to-directory"){
  mkdirSync(join(live,"tree"));trigger=join(live,"tree/swap");
  try{symlinkSync(target,trigger,"dir");}catch(error){if(process.platform==="win32"&&["EPERM","EACCES","ENOTSUP"].includes((error as NodeJS.ErrnoException).code??""))return;throw error;}
 }else{write(live,"tree/swap","old");trigger=join(live,"tree/swap");}
 const snapshot=await capture(live,state,{entries:row.mutation==="root-appearance"?["anchor","new"]:["tree"],fresh:true,readOnly:false,observation:{...quiet,settleMilliseconds:0,concurrency:1,...row.mutation==="quiet-wait-delete"?{modifiedAgeMs:()=>0,sleep:async()=>{quietSleeps++;},onRetry:()=>{retries++;}}:{}},afterCopy:async path=>{
  if(changed||path!==trigger)return;changed=true;
  if(row.mutation==="root-appearance")write(live,"new","new");
  else if(row.mutation==="remove-directory")rmSync(join(live,"tree","swap"),{recursive:true,force:true});
  else if(row.mutation==="quiet-wait-delete"){rmSync(trigger,{force:true});throw concurrentEditV1("roster",join(live,"tree"),undefined,"snapshot");}
  else if(row.mutation==="directory-to-file"){rmSync(join(live,"tree","swap"),{recursive:true,force:true});write(live,"tree/swap","new");}
  else{rmSync(trigger,{force:true});mkdirSync(trigger);write(live,"tree/swap/child","new");}
 }});
 expect(changed).toBe(true);
 if(row.mutation==="quiet-wait-delete"){expect(quietSleeps).toBe(1);expect(retries).toBe(0);expect(snapshot.attempts).toBe(1);}
 expect(physicalRoster(live)).toEqual(row.expected);
 expect(physicalRoster(snapshot.root)).toEqual(row.expected);
 expect(physicalRoster(target)).toEqual(["sentinel"]);
 expect(readFileSync(join(target,"sentinel"),"utf8")).toBe("untouched");
});

test("capture refuses a pre-existing leaf in its new private stage",async()=>{
 const live=fresh("live"),state=fresh("state"),row=exclusiveStage;
 for(const path of [row.first,row.second])write(live,path,row.content);
 let planted=false;
 await expect(capture(live,state,{entries:row.entries,observation:{...quiet,concurrency:1},afterCopy:path=>{
  if(planted)return;
  const other=path===join(live,row.first)?row.second:row.first;
  const base=checkoutSnapshotBaseV1(live,environment),stage=readdirSync(base).find(name=>name.startsWith(".t"));
  if(!stage)throw Error("Private checkout stage missing");
  write(join(base,stage),other,row.unexpected);planted=true;
 }})).rejects.toThrow();
 expect(planted).toBe(true);
 expect(readdirSync(checkoutSnapshotBaseV1(live,environment)).filter(name=>/^[0-9a-f]{12}$/u.test(name))).toEqual([]);
});

 test.skipIf(!python)("wide directory capture matches the language-independent seal",async()=>{
 const live=fresh("wide"),state=fresh("state");
 for(let d=0;d<wideCapture.directories;d++)for(let i=0;i<wideCapture.filesPerDirectory;i++)write(live,`src/${d}/${i}`,`content ${d} ${i}`);
 for(const directory of wideCapture.emptyDirectories)mkdirSync(join(live,directory),{recursive:true});
 const snapshot=await capture(live,state,{settle:false,observation:{...quiet,concurrency:16}});
 expect(physicalRoster(snapshot.root)).toEqual(physicalRoster(live));
 expect(snapshot.files).toBe(wideCapture.directories*wideCapture.filesPerDirectory);
 expect(snapshot.digest).toBe(wideCapture.digest);
 expect(independent(snapshot.root).digest).toBe(wideCapture.digest);
 expect(await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true})).toEqual({ok:true,digest:wideCapture.digest,changed:[],extra:[]});
 });

test("path order compares UTF-8 bytes without encoding and agrees with Buffer.compare",()=>{
 expect([...canonical.paths].sort(compareUtf8PathsV1)).toEqual(canonical.order);
 for(const left of canonical.paths)for(const right of canonical.paths)expect(Math.sign(compareUtf8PathsV1(left,right))).toBe(Math.sign(Buffer.compare(Buffer.from(left,"utf8"),Buffer.from(right,"utf8"))));
});

test("the row table holds rows in typed columns and yields the canonical text and row objects",()=>{
 const sha256="ab".repeat(32),table=new CheckoutRowTableV1();
 canonical.paths.forEach((path,index)=>index%3===0?table.addLink(path,"target/"+index):table.addFile(path,sha256,index,index%2===0));
 const unsorted=table.rows();
 expect(table.sort().text()).toBe(checkoutRowsTextV1(unsorted));
 expect(table.rows().map(row=>row.path)).toEqual(canonical.order);
 expect(table.totals().files).toBe(unsorted.filter(row=>row.kind==="file").length);
 expect(CheckoutRowTableV1.from(table.rows()).text()).toBe(table.text());
 expect(()=>table.addFile("x","not-a-digest",0,false)).toThrow();
});

test("a captured snapshot carries only its facts and its sealed rows are read into a compact table",async()=>{
 const live=fresh("lazy-rows"),state=fresh("lazy-state");write(live,"Cargo.toml","[workspace]\n");
 const snapshot=await capture(live,state,{settle:false});
 expect(Object.keys(snapshot).sort()).toEqual(["attempts","bytes","digest","files","id","links","origin","reused","root","state","version"]);
 const table=await readCheckoutSnapshotTableV1(snapshot.root);
 expect(table.length).toBe(1);
 expect(table.pathAt(0)).toBe("Cargo.toml");
 expect(table.text()).toBe(readFileSync(join(snapshot.root,protocol.rowsName),"utf8"));
});


test("the sealed row readers preserve UTF-8 across chunks and refuse malformed records",async()=>{
 const root=fresh("streamed-rows"),ledger=join(root,protocol.rowsName),fixture=streamedRows;
 const record=(path:string)=>"f\t"+path+"\t"+fixture.digest+"\t-\n";
 const paddedPath=(index:number)=>("prefix-"+index).padEnd(fixture.paddingPathWidth,"-");
 const prefix=Array.from({length:fixture.paddingRows},(_,index)=>record(paddedPath(index))).join("");
 const padding=record("padding".padEnd(fixture.lastPaddingPathWidth,"-"));
 expect(Buffer.byteLength(prefix+padding)+2).toBe(fixture.chunkBytes-2);
 const rows=Buffer.from(prefix+padding+record(fixture.utf8Path));
 writeFileSync(ledger,rows);
 const table=await readCheckoutSnapshotTableV1(root),files=await readCheckoutSnapshotRowsV1(root);
 expect(table.totals().files).toBe(fixture.files);
 expect(files.size).toBe(fixture.files);
 expect(files.get(fixture.utf8Path)).toBe(fixture.digest);
 const oracle=String.raw`import json,re,sys
from pathlib import Path
lines=Path(sys.argv[1]).read_bytes().decode("utf-8").split("\n")
if lines.pop()!="": sys.exit(1)
files={}
for line in lines:
    match=re.fullmatch(r"f\t([^\t]+)\t([a-f0-9]{64})\t[-x]",line)
    if not match or match[1] in files: sys.exit(1)
    files[match[1]]=match[2]
print(json.dumps([len(files),files.get(sys.argv[2])]))
`;
 const independentRows=()=>Bun.spawnSync([python!,"-I","-c",oracle,ledger,fixture.utf8Path]);
 if(python){
  const result=independentRows();
  expect(result.exitCode).toBe(0);
  expect(JSON.parse(result.stdout.toString())).toEqual([fixture.files,fixture.digest]);
 }
 const bad:Record<string,Uint8Array>={
  duplicate:Buffer.concat([rows,Buffer.from(record(paddedPath(0)))]),
  unterminated:rows.subarray(0,-1),
  "invalid-utf8":Buffer.concat([rows,Buffer.from([0xff,0x0a])]),
  bom:Buffer.concat([Buffer.from([0xef,0xbb,0xbf]),rows]),
 };
 for(const name of fixture.malformed){
  writeFileSync(ledger,bad[name]!);
  await expect(readCheckoutSnapshotTableV1(root),name).rejects.toThrow();
  await expect(readCheckoutSnapshotRowsV1(root),name).rejects.toThrow();
  if(python)expect(independentRows().exitCode,name).not.toBe(0);
 }
});

test("canonical row encoding emits bounded batches without changing their bytes",()=>{
 const fixture=streamedRows,table=new CheckoutRowTableV1();
 const suffix=new CheckoutRowTableV1();
 for(let index=0;index<fixture.encodingRows;index++)table.addFile("file-"+index,fixture.digest,0,false);
 table.addLink(fixture.utf8Path,"../"+fixture.utf8Path);
 suffix.addLink(fixture.utf8Path,"../"+fixture.utf8Path);
 const chunks=[...table.textChunks()];
 expect(chunks).toHaveLength(3);
 expect(chunks.at(-1)?.endsWith(suffix.text())).toBe(true);
 expect(chunks.join("")).toBe(table.text());
});

test("immutable verification refuses the same row bytes under a replacement identity",async()=>{
 const root=fresh("manifest-identity"),ledger=join(root,protocol.rowsName),body=Buffer.from("checkout metadata");
 const sha=createHash("sha256").update(body).digest("hex");
 const text="f\tmodel\t"+sha+"\t-\n",digest=createHash("sha256").update(text).digest("hex");
 writeFileSync(join(root,"model"),body);
 chmodSync(join(root,"model"),0o444);
 writeFileSync(ledger,text);
 writeFileSync(join(root,protocol.receiptName),JSON.stringify({digest}));
 expect(await verifyCheckoutSnapshotV1(root,{immutableFiles:true})).toMatchObject({ok:true,digest});
 let swapped=false;
 const result=await verifyCheckoutSnapshotV1(root,{immutableFiles:true,onProgress(){
  if(swapped)return;
  swapped=true;
  renameSync(ledger,root+"-previous-ledger");
  writeFileSync(ledger,text);
 }});
 expect(swapped).toBe(true);
 expect(result).toEqual({ok:false,digest:"",changed:[],extra:[]});
});
