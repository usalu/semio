import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,copyFileSync,cpSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {basename,dirname,extname,join,relative as relativePath,resolve,sep} from "node:path";
import {type NativeHoldReasonV1,nativePromotionProofV1,nativePromotionHoldsV1,promoteNativeV1,gateCompanionsV1,gateClosureV1,runBootV1,nativeUpgradeHoldV1,rebaseliningV1,nativePromotionDueV1,promoteVerifiedNativeV1,bootChannelPolicyV1,diskPressureV1,freeDiskInBackgroundV1,lockHolderV1,clearReplicaTmpV1,startWatchdogV1,bootProgressV1,selfTestScaleV1,pruneRunsV1,selectRunFoldersV1,restoreGateV1,pruneSnapshots,recordBootFaultV1,adoptNativeV1,bootChannelV1,gateNativeV1,refreshGateV1,limitsV1,nativeEngineV1,nativePublicationV1,nativeRecordsV1,nativeSourceDigestsV1,nativeUpgradeV1,publishBootstrapV1,publishNativeV1,stageNativeV1,upgradeNativeFromStoreV1} from "../🟨️.mjs";
import nativeSchema from "../../🔄️native/🧬️schema/🔣️.json" with {type:"json"};
import nativeFixture from "../../🔄️native/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import {endSandboxesV1,running,scratch,sandbox,startShim,until,phaseOf,ranOf,stopShim,cleanEnvironment,sha,put,relative,reporting,program,sourceDirectory} from "./🧰️support.ts";

setDefaultTimeout(180_000);
afterAll(endSandboxesV1);

test("a machine that chose the native engine runs `repo replica run --handover` for the worktree and falls back to the script daemon when it does not start, and without the choice runs the script daemon",async()=>{
 const native=(label:string,body:string,choose:boolean)=>{
  const box=sandbox(label),bin=join(box.base,"bin");
  mkdirSync(bin,{recursive:true});
  const fake=join(bin,"repo");
  writeFileSync(fake,body);chmodSync(fake,0o755);
  if(choose)writeFileSync(join(box.entry,"engine"),"rust\n");
  return {box,fake};
 };
 const good=`#!/bin/sh\nmkdir -p "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot"\nprintf '%s' "$*" > "$SEMIO_FLEET_BOOT_ROOT/native.txt"\nprintf '{"pid":%s,"waiting":false}' "$$" > "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot/ready.json"\ntrap 'exit 0' TERM INT\nwhile :; do sleep 0.1; done\n`;
 const chosen=native("native-chosen",good,true);
 const shim=startShim(chosen.box,{SEMIO_FLEET_REPO:chosen.fake});
 await until(()=>existsSync(join(chosen.box.repo,"native.txt"))&&phaseOf(chosen.box)==="running");
 expect(readFileSync(join(chosen.box.repo,"native.txt"),"utf8")).toBe(`replica run --handover --worktree ${chosen.box.repo}`);
 expect(ranOf(chosen.box)).toBe("");
 expect<unknown>([0,143]).toContain(await stopShim(shim));
 const broken=native("native-broken","#!/bin/sh\nexit 3\n",true);
 const second=startShim(broken.box,{SEMIO_FLEET_REPO:broken.fake});
 await until(()=>ranOf(broken.box).startsWith("worktree")&&phaseOf(broken.box)==="running");
 expect<unknown>([0,143]).toContain(await stopShim(second));
 const unchosen=native("native-unchosen",good,false);
 const third=startShim(unchosen.box,{SEMIO_FLEET_REPO:unchosen.fake});
 await until(()=>ranOf(unchosen.box).startsWith("worktree")&&phaseOf(unchosen.box)==="running");
 expect(existsSync(join(unchosen.box.repo,"native.txt"))).toBe(false);
 expect<unknown>([0,143]).toContain(await stopShim(third));
});

const nativeTarget=():string=>`${{darwin:"darwin",win32:"win32"}[process.platform as string]??"linux"}-${{arm64:"aarch64",x64:"x86_64",ia32:"x86"}[process.arch as string]??process.arch}`;
const selfChecking=(ok:boolean,counter:string):string=>`#!/bin/sh\necho x >> "${counter}"\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":${ok}${ok?"":',"error":"broken"'}}'; ${ok?"exit 0":"exit 1"}; fi\n`;

test("the health gate lets the native daemon run only for a binary whose self-check passed, once per binary, and fetches a missing binary from the sealed offer of the store",async()=>{
 const box=sandbox("gate",{store:true}),limits={...limitsV1({}),gateMs:20_000,gateRetryMs:600_000},environment=cleanEnvironment(),counter=join(box.base,"calls.txt"),file=join(box.entry,"native","repo");
 const calls=():number=>existsSync(counter)?readFileSync(counter,"utf8").trim().split("\n").length:0;
 expect(await gateNativeV1(box.entry,box.store,environment,limits)).toBe(false);
 expect(nativeEngineV1(box.entry,box.repo,environment)).toBeUndefined();
 const offered=selfChecking(true,counter),digest=sha("native-code"),name=`bin/repo-${nativeTarget()}${process.platform==="win32"?".exe":""}`;
 put(join(box.store,"v1","bootstrap","code",digest),`files/${name}`,offered);
 writeFileSync(join(box.store,"v1","bootstrap","code",digest,"sealed.json"),JSON.stringify({version:1,digest,createdMs:Date.now(),moduleRoot:relative,files:[{path:name,bytes:Buffer.byteLength(offered),sha256:sha(offered)}]}));
 rmSync(join(box.entry,"native","gate.json"),{force:true});
 expect(await gateNativeV1(box.entry,box.store,environment,limits)).toBe(true);
 expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(digest);
 expect(nativeEngineV1(box.entry,box.repo,environment)?.args).toEqual(["replica","run","--handover","--worktree",box.repo]);
 const first=calls();expect(first).toBe(1);
 expect(await gateNativeV1(box.entry,box.store,environment,limits)).toBe(true);
 expect(calls()).toBe(first);
 writeFileSync(file,selfChecking(false,counter));chmodSync(file,0o755);
 expect(nativeEngineV1(box.entry,box.repo,environment)).toBeUndefined();
 expect(await gateNativeV1(box.entry,box.store,environment,limits)).toBe(false);
 expect(JSON.parse(readFileSync(join(box.entry,"native","gate.json"),"utf8")).reason).toContain("broken");
 const after=calls();
 expect(await gateNativeV1(box.entry,box.store,environment,limits)).toBe(false);
 expect(calls()).toBe(after);
 writeFileSync(join(box.entry,"engine"),"script\n");
 writeFileSync(file,offered);
 expect(await gateNativeV1(box.entry,box.store,environment,limits)).toBe(true);
 expect(nativeEngineV1(box.entry,box.repo,environment)).toBeUndefined();
});

test("an installed binary is staged as a fresh file after its self-check, the installed daemon binary stays when the check fails and an identical binary changes nothing",async()=>{
 const box=sandbox("stage",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),counter=join(box.base,"calls.txt"),file=join(box.entry,"native","repo"),lines:string[]=[];
 const staged=join(box.base,"installed-repo"),body=selfChecking(true,counter),broken=join(box.base,"broken-repo");
 writeFileSync(staged,body);writeFileSync(broken,selfChecking(false,counter));
 const first=await stageNativeV1(box.entry,staged,environment,limits,line=>lines.push(line));
 expect(first).toEqual({action:"staged",digest:sha(body),sourceDigest:null});
 expect(readFileSync(file,"utf8")).toBe(body);
 expect(statSync(file).mode&0o111).not.toBe(0);
 expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(sha(body));
 expect(JSON.parse(readFileSync(join(box.entry,"native","gate.json"),"utf8"))).toMatchObject({ok:true,sha256:sha(body)});
 expect(nativeEngineV1(box.entry,box.repo,environment)?.args).toEqual(["replica","run","--handover","--worktree",box.repo]);
 expect(readdirSync(join(box.entry,"native")).filter(name=>name.startsWith(".repo."))).toEqual([]);
 const inode=statSync(file).ino;
 expect(await stageNativeV1(box.entry,staged,environment,limits)).toEqual({action:"current",digest:sha(body),sourceDigest:null});
 expect(statSync(file).ino).toBe(inode);
 const refused=await stageNativeV1(box.entry,broken,environment,limits,line=>lines.push(line));
 expect(refused.action).toBe("refused");
 expect(refused.reason).toContain("broken");
 expect(readFileSync(file,"utf8")).toBe(body);
 expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(sha(body));
 expect(readdirSync(join(box.entry,"native")).filter(name=>name.startsWith(".repo."))).toEqual([]);
 expect(lines.join("\n")).toContain("failed its self-check");
 expect((await stageNativeV1(box.entry,join(box.base,"absent"),environment,limits)).action).toBe("refused");
 const next=selfChecking(true,counter)+"# newer\n";
 writeFileSync(staged,next);
 expect((await stageNativeV1(box.entry,staged,environment,limits)).action).toBe("staged");
 expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(sha(next));
 expect(statSync(file).ino).not.toBe(inode);
});

/** 🧾️ The hold reasons the declaration `NativeHoldReasonV1` names: an exhaustive record, so the compiler fails when the declaration gains or loses a reason and the test below fails when the schema enum differs. */
const declaredHoldReasons:Readonly<Record<NativeHoldReasonV1,true>>={rebaseline:true,dwell:true,quiet:true};

/** 🧾️ Whether `value` is a hold reason of the `HoldReason` enum of the native schema, the one definition. */
const isHoldReasonV1=(value:string|null):value is NativeHoldReasonV1=>value!==null&&nativeSchema.definitions.HoldReason.enum.includes(value);

/** 🧾️ Admits the expected hold reason of a fixture row: a reason of the schema enum or null, and throws on anything else. */
const holdReasonV1=(value:string|null):NativeHoldReasonV1|null=>{
 if(value===null||isHoldReasonV1(value))return value;
 throw Error(`the fixture names the unknown hold reason ${value}`);
};

test("the hold reasons of the declaration, the keys of Hold and the Rust twin are the enum of the native schema",()=>{
 const reasons=[...nativeSchema.definitions.HoldReason.enum].sort(),keys=Object.keys(nativeSchema.definitions.Hold.const).sort();
 expect(Object.keys(declaredHoldReasons).sort()).toEqual(reasons);
 expect(keys).toEqual(reasons);
 expect(nativeFixture.hold.every(row=>row.expect===null||nativeSchema.definitions.HoldReason.enum.includes(row.expect))).toBe(true);
});

test("the publication policy of the boot program is the one of the native schema and its upgrade rule gives the verdict of every row of the shared fixture",()=>{
 expect(nativePublicationV1).toEqual(nativeSchema.definitions.Publication.const);
 for(const row of nativeFixture.upgrade){
  const records=row.records.map(record=>({version:1 as const,bytes:1,generation:null,publisher:"g1-m01",...record}));
  expect(nativeUpgradeV1({records,installed:row.installed,target:row.target,nowMs:row.nowMs}),row.name).toEqual({action:row.expect.action as "none"|"current"|"stage",sha256:row.expect.sha256});
 }
 for(const row of nativeFixture.hold)expect(nativeUpgradeHoldV1(row),row.name).toBe(holdReasonV1(row.expect));
 for(const row of nativeFixture.verify)expect(nativePromotionDueV1(row),row.name).toBe(row.expect);
 for(const row of nativeFixture.proof)expect(nativePromotionProofV1(row),row.name).toBe(row.proof);
 for(const row of nativeFixture.promotion)expect(nativePromotionHoldsV1(row.record,row.marker),row.name).toBe(row.holds);
});

test("a promotion is written once by a landed flight into the record directory, only then a daemon adopts the record, and a newer record without a promotion is ignored",async()=>{
 const box=sandbox("promotion",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),file=join(box.entry,"native","repo"),source=join(box.base,"binary"),target=nativeTarget();
 const sources="b".repeat(64),next="c".repeat(64),old=reporting(null,join(box.base,"calls.txt"),"# old"),first=reporting(sources,join(box.base,"calls.txt"),"# first"),second=reporting(next,join(box.base,"calls.txt"),"# second");
 writeFileSync(source,old);
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const installedAt=Math.floor(statSync(file).mtimeMs);
 writeFileSync(source,first);expect(publishNativeV1(box.store,source,{sourceDigest:sources,publisher:"g1-m01",nowMs:installedAt+10_000})).toBe(true);
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+20_000),"an unpromoted record is never adopted").toEqual({action:"none",digest:null});
 expect(promoteNativeV1(box.store,{flight:"flight-86",nowMs:installedAt+30_000})).toEqual({promoted:true,already:false,target,sha256:sha(first)});
 expect(promoteNativeV1(box.store,{flight:"flight-86",nowMs:installedAt+31_000}).already).toBe(true);
 writeFileSync(source,second);expect(publishNativeV1(box.store,source,{sourceDigest:next,publisher:"g1-m01",nowMs:installedAt+40_000})).toBe(true);
 const staged=await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+50_000);
 expect(staged.action,"the newer unpromoted record waits, the promoted one is adopted").toBe("staged");expect(staged.digest).toBe(sha(first));
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+60_000)).toEqual({action:"current",digest:null});
 expect(()=>promoteNativeV1(box.store,{flight:"",nowMs:1})).toThrow();
 expect(()=>promoteNativeV1(box.store,{flight:"flight-86",sha256:"9".repeat(64)})).toThrow();
 expect(promoteNativeV1(box.store,{flight:"flight-87",sha256:sha(second),nowMs:installedAt+70_000}).promoted).toBe(true);
 expect((await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+80_000)).action).toBe("staged");
});

test("a published native binary is listed once, only the newest records stay, and a malformed record is skipped",()=>{
 const box=sandbox("publish",{store:true}),source=join(box.base,"binary"),target="darwin-aarch64",options=(nowMs:number)=>({target,sourceDigest:"a".repeat(64),publisher:"g1-m01",nowMs});
 writeFileSync(source,"one");
 expect(publishNativeV1(box.store,source,options(1000))).toBe(true);
 expect(publishNativeV1(box.store,source,options(2000))).toBe(false);
 expect(nativeRecordsV1(box.store,target).map(row=>[row.publishedAtMs,row.sha256,row.bytes,row.sourceDigest])).toEqual([[1000,sha("one"),3,"a".repeat(64)]]);
 expect(nativeRecordsV1(box.store,"win32-x86_64")).toEqual([]);
 for(const [index,body] of ["two","three","four","five","six"].entries()){writeFileSync(source,body);publishNativeV1(box.store,source,{...options(3000+index),sourceDigest:String(index+1).repeat(64)});}
 expect(nativeRecordsV1(box.store,target).map(row=>row.publishedAtMs)).toEqual([3004,3003,3002,3001]);
 const broken=join(box.store,"v1","native",target,"000000000000009-ffffffffffffffff");mkdirSync(broken,{recursive:true});writeFileSync(join(broken,"native.json"),"{\"version\":1}");
 expect(nativeRecordsV1(box.store,target)).toHaveLength(4);
 expect(readdirSync(join(box.store,"v1","native",target)).filter(name=>name.startsWith("."))).toEqual([]);
});

test("a store that does not answer never blocks the boot: the record of the native binary and the event pins are read asynchronously and each read ends after the store limit",async()=>{
 if(process.platform==="win32")return;
 const box=sandbox("blocked-store",{store:true}),target=nativeTarget(),limits={...limitsV1({}),storeMs:300,gateMs:20_000},environment=cleanEnvironment(),fifos:string[]=[];
 const fifo=(path:string)=>{mkdirSync(dirname(path),{recursive:true});expect(spawnSync("mkfifo",[path]).status).toBe(0);fifos.push(path);};
 fifo(join(box.store,"v1","native",target,"000000000000001-aaaaaaaaaaaaaaaa","native.json"));
 fifo(join(box.store,"v1","bootstrap","event-pins.json"));
 let turns=0,looping=true;const loop=(async()=>{while(looping){await new Promise<void>(done=>setImmediate(done));turns++;}})();
 try{
  expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits)).toEqual({action:"none",digest:null});
  expect(await bootChannelV1({entry:box.entry,store:box.store,worktree:box.repo,moduleRel:relative,environment,limits,say:()=>{}})).not.toBe("installed");
  expect(turns,"the event loop kept running while the store was blocked, and both reads ended at their limit").toBeGreaterThan(5);
 }finally{looping=false;await loop;for(const path of fifos)spawnSync("sh",["-c",`: > "${path}"`],{timeout:2000});}
});

test("a source digest that names one binary of a target names no other of it and a sealed entry is never overwritten with other content",()=>{
 const box=sandbox("one-digest",{store:true}),source=join(box.base,"binary"),target=nativeTarget(),digest="c".repeat(64),entry=join(box.store,"v1","bootstrap","code",digest),options=(nowMs:number,publisher:string)=>({target,sourceDigest:digest,publisher,nowMs});
 writeFileSync(source,"first build");
 expect(publishNativeV1(box.store,source,options(1000,"g1-server"))).toBe(true);
 writeFileSync(source,"second build");
 expect(()=>publishNativeV1(box.store,source,options(2000,"g1-server"))).toThrow("already names");
 expect(()=>publishNativeV1(box.store,source,options(3000,"g1-m02"))).toThrow("already names");
 expect(nativeRecordsV1(box.store,target)).toHaveLength(1);
 const seal=readFileSync(join(entry,"sealed.json"),"utf8");
 expect(()=>publishBootstrapV1(box.store,{...nativeRecordsV1(box.store,target)[0]!,sha256:sha("second build")})).toThrow("never overwritten");
 expect(readFileSync(join(entry,"sealed.json"),"utf8")).toBe(seal);
 writeFileSync(source,"first build");
 expect(publishNativeV1(box.store,source,options(4000,"g1-server"))).toBe(false);
});

test("the publication writes the entry that shipped updaters read: a sealed snapshot named by the source digest, linked to the payload, healed when damaged and kept for a record that names it",async()=>{
 const box=sandbox("bootstrap",{store:true}),source=join(box.base,"binary"),target=nativeTarget(),name=`bin/repo-${target}${target.startsWith("win32")?".exe":""}`,digest="a".repeat(64),entry=join(box.store,"v1","bootstrap","code",digest),policy=nativeSchema.definitions.Publication.const.bootstrap;
 for(const row of nativeFixture.bootstrap){
  const windows=row.target.startsWith("win32"),name=`bin/repo-${row.target}${windows?".exe":""}`;
  expect(row.sourceDigest===null?null:[...policy.directory,row.sourceDigest].join("/"),row.name).toBe(row.entry);
  expect(row.sourceDigest===null?null:`${policy.files}/${name}`,row.name).toBe(row.binary);
  expect(row.sourceDigest===null?[]:[name],row.name).toEqual(row.files);
 }
 writeFileSync(source,"native binary");
 expect(publishNativeV1(box.store,source,{target,sourceDigest:digest,publisher:"g1-m01",nowMs:1000})).toBe(true);
 const seal=JSON.parse(readFileSync(join(entry,policy.seal),"utf8")) as {digest:string;files:{path:string;bytes:number;sha256:string;executable:boolean}[]};
 expect(seal.digest).toBe(digest);
 expect(seal.files).toEqual([{path:name,bytes:13,sha256:sha("native binary"),executable:process.platform!=="win32"}]);
 const file=join(entry,"files",...name.split("/"));
 expect(readFileSync(file,"utf8")).toBe("native binary");
 const {listStoreCodeV1,verifyCodeSnapshotV1}=await import("../../../🛡️resilience/🟦️.ts");
 expect((await listStoreCodeV1(box.store)).map(item=>item.digest)).toEqual([digest]);
 expect(await verifyCodeSnapshotV1(entry)).toBeNull();
 expect(readdirSync(join(box.store,"v1","bootstrap","code")).filter(name=>name.startsWith("."))).toEqual([]);
 expect(nativeSourceDigestsV1(box.store)).toEqual([digest]);
 expect(nativeSourceDigestsV1(box.store,"win32-x86_64")).toEqual([]);
 expect(publishNativeV1(box.store,source,{target,sourceDigest:digest,publisher:"g1-m01",nowMs:2000})).toBe(false);
 rmSync(file);writeFileSync(file,"tampered");
 expect(publishNativeV1(box.store,source,{target,sourceDigest:digest,publisher:"g1-m01",nowMs:3000}),"an existing record heals its damaged entry").toBe(false);
 expect(readFileSync(file,"utf8")).toBe("native binary");
 rmSync(entry,{recursive:true,force:true});
 expect(publishBootstrapV1(box.store,nativeRecordsV1(box.store,target)[0]!)).toBe(true);
 expect(publishBootstrapV1(box.store,nativeRecordsV1(box.store,target)[0]!)).toBe(false);
 writeFileSync(source,"without sources");
 publishNativeV1(box.store,source,{target:nativeTarget()==="linux-x86_64"?"darwin-aarch64":"linux-x86_64",publisher:"g1-m01",nowMs:4000});
 expect(readdirSync(join(box.store,"v1","bootstrap","code"))).toEqual([digest]);
});

test("a worker stages the newest published native binary of its platform behind its record: payload digest, self-check and source digest; a tampered or foreign binary never replaces the installed one",async()=>{
 const box=sandbox("upgrade",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),counter=join(box.base,"calls.txt"),file=join(box.entry,"native","repo"),target=nativeTarget(),lines:string[]=[],source=join(box.base,"binary");
 const sources="b".repeat(64),body=reporting(sources,counter,"# published"),old=reporting(null,counter,"# old");
 writeFileSync(source,old);
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const installedAt=Math.floor(statSync(file).mtimeMs);
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+1)).toEqual({action:"none",digest:null});
 writeFileSync(source,body);
 publishNativeV1(box.store,source,{sourceDigest:sources,publisher:"g1-m01",nowMs:installedAt-10_000});
 promoteNativeV1(box.store,{flight:"flight-test",nowMs:1});
 expect((await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+1)).action,"a publication older than the installed file is current").toBe("current");
 rmSync(join(box.store,"v1","native"),{recursive:true,force:true});
 expect(publishNativeV1(box.store,source,{sourceDigest:sources,publisher:"g1-m01",nowMs:installedAt+10_000})).toBe(true);
 promoteNativeV1(box.store,{flight:"flight-test",nowMs:1});
 const inode=statSync(file).ino,staged=await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,line=>lines.push(line),installedAt+20_000);
 expect(staged).toEqual({action:"staged",digest:sha(body),sourceDigest:sources});
 expect(readFileSync(file,"utf8")).toBe(body);expect(statSync(file).ino).not.toBe(inode);
 expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(sources);
 expect((await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+30_000)).action).toBe("current");
 const foreign=reporting("c".repeat(64),counter,"# foreign");writeFileSync(source,foreign);
 publishNativeV1(box.store,source,{sourceDigest:"d".repeat(64),publisher:"g1-m02",nowMs:installedAt+40_000});
 promoteNativeV1(box.store,{flight:"flight-test",nowMs:1});
 const refused=await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,line=>lines.push(line),installedAt+50_000);
 expect(refused.action).toBe("refused");expect(refused.reason).toContain("of its record");
 expect(readFileSync(file,"utf8")).toBe(body);
 const record=nativeRecordsV1(box.store,target)[0]!;
 writeFileSync(join(record.directory,process.platform==="win32"?"repo.exe":"repo"),"tampered");
 const tampered=await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+60_000);
 expect(tampered.action).toBe("refused");expect(tampered.reason).toContain("does not match its record");
 expect(readFileSync(file,"utf8")).toBe(body);
 expect(readdirSync(join(box.entry,"native")).filter(name=>name.startsWith(".repo."))).toEqual([]);
});

test("without an engine file a machine runs the script daemon until the health gate passes, then hands over to the native daemon by itself, and a native daemon that does not start is gated off",async()=>{
 const daemon=(counter:string)=>`#!/bin/sh\necho x >> "${counter}"\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":true}'; exit 0; fi\nmkdir -p "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot"\nprintf '%s' "$*" > "$SEMIO_FLEET_BOOT_ROOT/native.txt"\nprintf '{"pid":%s,"waiting":false}' "$$" > "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot/ready.json"\ntrap 'exit 0' TERM INT\nwhile :; do sleep 0.1; done\n`;
 const box=sandbox("auto",{store:true}),counter=join(box.base,"calls.txt"),name=`bin/repo-${nativeTarget()}${process.platform==="win32"?".exe":""}`,body=daemon(counter),digest=sha("auto-native");
 const shim=startShim(box,{SEMIO_FLEET_ENTRY_EARLY_MS:"200",SEMIO_FLEET_ENTRY_BACKOFF_MS:"100",SEMIO_FLEET_ENTRY_GATE_RETRY_MS:"300"});
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 expect(existsSync(join(box.repo,"native.txt"))).toBe(false);
 put(join(box.store,"v1","bootstrap","code",digest),`files/${name}`,body);
 writeFileSync(join(box.store,"v1","bootstrap","code",digest,"sealed.json"),JSON.stringify({version:1,digest,createdMs:Date.now(),moduleRoot:relative,files:[{path:name,bytes:Buffer.byteLength(body),sha256:sha(body)}]}));
 await until(()=>existsSync(join(box.repo,"native.txt"))&&phaseOf(box)==="running",60_000);
 expect(readFileSync(join(box.repo,"native.txt"),"utf8")).toBe(`replica run --handover --worktree ${box.repo}`);
 expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(digest);
 expect<unknown>([0,143]).toContain(await stopShim(shim));
});

test("a boot cycle brings an installed native binary forward to the newest published one, for the auto engine and for the rust engine unless a binary is pinned, never for script, so a directed restart upgrades a machine whose own daemon cannot",async()=>{
 const box=sandbox("adopt",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),counter=join(box.base,"calls.txt"),file=join(box.entry,"native","repo"),source=join(box.base,"binary"),sources="e".repeat(64);
 const body=reporting(sources,counter,"# published"),old=reporting(null,counter,"# old");
 expect(await adoptNativeV1(box.entry,box.store,environment,limits)).toBe("none");
 writeFileSync(source,old);
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const installedAt=Math.floor(statSync(file).mtimeMs);
 writeFileSync(source,body);
 publishNativeV1(box.store,source,{sourceDigest:sources,publisher:"g1-m01",nowMs:installedAt+10_000});
 promoteNativeV1(box.store,{flight:"flight-test",nowMs:1});
 expect(await adoptNativeV1(box.entry,undefined,environment,limits)).toBe("none");
 writeFileSync(join(box.entry,"engine"),"script\n");
 expect(await adoptNativeV1(box.entry,box.store,environment,limits)).toBe("none");
 expect(readFileSync(file,"utf8")).toBe(old);
 writeFileSync(join(box.entry,"engine"),"rust\n");
 expect(await adoptNativeV1(box.entry,box.store,{...environment,SEMIO_FLEET_REPO:"/pinned/binary"},limits)).toBe("none");
 expect(readFileSync(file,"utf8")).toBe(old);
 const verdict=await adoptNativeV1(box.entry,box.store,environment,limits);
 expect(verdict).toBe("staged");
 expect(readFileSync(file,"utf8")).toBe(body);
 rmSync(join(box.entry,"engine"));
});

const nativeBeatProgram=(turns:boolean):string=>`import {mkdirSync,writeFileSync} from "node:fs";\nimport {join} from "node:path";\nconst root=process.env.SEMIO_FLEET_BOOT_ROOT,boot=join(root,".cache","f","boot");\nmkdirSync(boot,{recursive:true});\nwriteFileSync(join(root,"native.txt"),"ran");\nwriteFileSync(join(boot,"ready.json"),JSON.stringify({pid:process.pid,waiting:false}));\nlet turns=1;const beat=()=>{${turns?"turns++;":""}writeFileSync(join(boot,"beat.json"),JSON.stringify({version:1,pid:process.pid,parent:process.ppid,startedMs:Date.now(),wallMs:Date.now(),phase:"run",base:root,source:"worktree",lagMs:5000,activity:"idle",turns}));};\nbeat();setInterval(beat,100);\n`;

test("a native daemon whose first turn outlasts the kill limit while its beat continues survives, one without progress for the native limit is ended, and one whose turns advance is not",async()=>{
 const run=async(label:string,turns:boolean,nativeKill:string)=>{
  const box=sandbox(label),bin=join(box.base,"bin");
  mkdirSync(bin,{recursive:true});
  const script=join(bin,"native.mjs"),fake=join(bin,"repo");
  writeFileSync(script,nativeBeatProgram(turns));writeFileSync(fake,`#!/bin/sh\nexec "${process.execPath}" "${script}" "$@"\n`);chmodSync(fake,0o755);
  writeFileSync(join(box.entry,"engine"),"rust\n");
  const shim=startShim(box,{SEMIO_FLEET_REPO:fake,SEMIO_FLEET_ENTRY_KILL_MS:"1000",SEMIO_FLEET_ENTRY_NATIVE_KILL_MS:nativeKill,SEMIO_FLEET_ENTRY_EARLY_MS:"200"});
  await until(()=>phaseOf(box)==="running");
  await new Promise(resolve=>setTimeout(resolve,3500));
  const ended=existsSync(join(box.repo,".cache","f","boot","loop-blocked-restart.json"));
  await stopShim(shim);
  return ended;
 };
 expect(await run("native-slow-first-turn",false,"600000")).toBe(false);
 expect(await run("native-no-progress",false,"1500")).toBe(true);
 expect(await run("native-progress",true,"1500")).toBe(false);
});

test("a running daemon promotes the record of the binary it runs by itself, once, only after its dwell, healthy, without a rebaseline in force and never the record of another binary",async()=>{
 const box=sandbox("promote-verified",{store:true}),source=join(box.base,"binary"),other=join(box.base,"other"),dwell=nativePublicationV1.promotionDwellMilliseconds,target=nativeTarget();
 writeFileSync(source,reporting("b".repeat(64),join(box.base,"calls.txt"),"# run"));writeFileSync(other,reporting("c".repeat(64),join(box.base,"calls.txt"),"# other"));
 publishNativeV1(box.store,source,{sourceDigest:"b".repeat(64),publisher:"g1-m01",nowMs:1000});publishNativeV1(box.store,other,{sourceDigest:"c".repeat(64),publisher:"g1-m01",nowMs:2000});
 const running=sha(readFileSync(source)),options={launched:running,uptimeMs:dwell,rebaselineAgeMs:null,healthy:true,flight:"dwell:g1-m01",milliseconds:5000,nowMs:3000};
 for(const refused of [{uptimeMs:dwell-1},{healthy:false},{rebaselineAgeMs:0},{rebaselineAgeMs:86_400_000},{launched:undefined},{launched:"9".repeat(64)}])expect(await promoteVerifiedNativeV1(box.store,{...options,...refused}),JSON.stringify(refused)).toBe(false);
 expect(nativeRecordsV1(box.store,target).map(row=>row.promoted)).toEqual([false,false]);
 expect(await promoteVerifiedNativeV1(box.store,options)).toBe(true);
 expect(nativeRecordsV1(box.store,target).map(row=>[row.sha256===running,row.promoted])).toEqual([[false,false],[true,true]]);
 expect(await promoteVerifiedNativeV1(box.store,options)).toBe(false);
});

test("a native daemon that runs a published binary nobody promoted promotes it after its promotion dwell and the store upgrade path is alive again",async()=>{
 const box=sandbox("takeover-promotes",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),source=join(box.base,"binary"),started=join(box.repo,"started.txt"),target=nativeTarget();
 const daemon=(tag:string,digest:string)=>`#!/bin/sh\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":true,"digest":"${digest}"}'; exit 0; fi\nmkdir -p "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot"\necho ${tag} >> "${started}"\nprintf '{"pid":%s,"waiting":false}' "$$" > "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot/ready.json"\ntrap 'exit 0' TERM INT\nwhile :; do sleep 0.1; done\n`;
 const first="c".repeat(64);
 writeFileSync(source,daemon("old",first));
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 expect(publishNativeV1(box.store,source,{sourceDigest:first,publisher:"g1-m01",nowMs:Date.now()})).toBe(true);
 expect(nativeRecordsV1(box.store,target)[0]!.promoted).toBe(false);
 const controller=new AbortController(),shimEnvironment=cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:box.entry,SEMIO_FLEET_ENTRY_EARLY_MS:"200",SEMIO_FLEET_ENTRY_READY_MS:"20000",SEMIO_FLEET_ENTRY_POLL_MS:"50",SEMIO_FLEET_ENTRY_BACKOFF_MS:"100",SEMIO_FLEET_ENTRY_BACKOFF_MAX_MS:"200",SEMIO_FLEET_ENTRY_GRACE_MS:"3000",SEMIO_FLEET_ENTRY_STORE_MS:"2000",SEMIO_FLEET_ENTRY_TAKEOVER_MS:"400",SEMIO_FLEET_ENTRY_GATE_MS:"20000",SEMIO_FLEET_ENTRY_PROMOTION_DWELL_MS:"1500"});
 const shim=runBootV1({entry:box.entry,worktree:box.repo,moduleRel:relative,storeRoot:()=>box.store,environment:shimEnvironment,limits:{...limitsV1(shimEnvironment),takeoverDwellMs:0,takeoverQuietMs:0},args:["run"],say:()=>{}},controller.signal);
 await until(()=>phaseOf(box)==="running",60_000);
 expect(nativeRecordsV1(box.store,target)[0]!.promoted).toBe(false);
 await until(()=>nativeRecordsV1(box.store,target)[0]!.promoted,60_000);
 expect(JSON.parse(readFileSync(join(nativeRecordsV1(box.store,target)[0]!.directory,"promoted.json"),"utf8")).flight).toBe("dwell:w1");
 controller.abort();expect<unknown>([0,143]).toContain(await shim);
});

test("a running native daemon takes a newly published native binary by itself after its self-check, once per published binary, and not while it starts",async()=>{
 const box=sandbox("takeover",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),file=join(box.entry,"native","repo"),source=join(box.base,"binary"),started=join(box.repo,"started.txt");
 const daemon=(tag:string,digest:string)=>`#!/bin/sh\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":true,"digest":"${digest}"}'; exit 0; fi\nmkdir -p "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot"\necho ${tag} >> "${started}"\nprintf '{"pid":%s,"waiting":false}' "$$" > "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot/ready.json"\ntrap 'exit 0' TERM INT\nwhile :; do sleep 0.1; done\n`;
 const first="c".repeat(64),second="d".repeat(64),lines=()=>existsSync(started)?readFileSync(started,"utf8").trim().split("\n"):[];
 writeFileSync(source,daemon("old",first));
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const controller=new AbortController(),shimEnvironment=cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:box.entry,SEMIO_FLEET_ENTRY_EARLY_MS:"200",SEMIO_FLEET_ENTRY_READY_MS:"20000",SEMIO_FLEET_ENTRY_POLL_MS:"50",SEMIO_FLEET_ENTRY_BACKOFF_MS:"100",SEMIO_FLEET_ENTRY_BACKOFF_MAX_MS:"200",SEMIO_FLEET_ENTRY_GRACE_MS:"3000",SEMIO_FLEET_ENTRY_STORE_MS:"2000",SEMIO_FLEET_ENTRY_TAKEOVER_MS:"400",SEMIO_FLEET_ENTRY_GATE_MS:"20000"});
 const shim=runBootV1({entry:box.entry,worktree:box.repo,moduleRel:relative,storeRoot:()=>box.store,environment:shimEnvironment,limits:{...limitsV1(shimEnvironment),takeoverDwellMs:0,takeoverQuietMs:0},args:["run"],say:()=>{}},controller.signal);
 await until(()=>lines().length===1&&phaseOf(box)==="running",60_000);
 expect(lines()).toEqual(["old"]);
 await Bun.sleep(1500);expect(lines()).toEqual(["old"]);
 writeFileSync(source,daemon("new",second));
 expect(publishNativeV1(box.store,source,{sourceDigest:second,publisher:"g1-m01",nowMs:Date.now()+1000})).toBe(true);
 promoteNativeV1(box.store,{flight:"flight-test",nowMs:1});
 await until(()=>lines().length===2,60_000);
 expect(lines()).toEqual(["old","new"]);expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(second);
 await Bun.sleep(2500);expect(lines()).toEqual(["old","new"]);
 controller.abort();expect<unknown>([0,143]).toContain(await shim);
});

test("a running native daemon hands over to an installed binary that replaced the one it runs although the store holds nothing newer, once",async()=>{
 const box=sandbox("takeover-installed",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),source=join(box.base,"binary"),started=join(box.repo,"started.txt");
 const daemon=(tag:string,digest:string)=>`#!/bin/sh\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":true,"digest":"${digest}"}'; exit 0; fi\nmkdir -p "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot"\necho ${tag} >> "${started}"\nprintf '{"pid":%s,"waiting":false}' "$$" > "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot/ready.json"\ntrap 'exit 0' TERM INT\nwhile :; do sleep 0.1; done\n`;
 const first="e".repeat(64),second="f".repeat(64),lines=()=>existsSync(started)?readFileSync(started,"utf8").trim().split("\n"):[];
 writeFileSync(source,daemon("old",first));
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const shim=startShim(box,{SEMIO_FLEET_ENTRY_EARLY_MS:"200",SEMIO_FLEET_ENTRY_TAKEOVER_MS:"400",SEMIO_FLEET_ENTRY_GATE_MS:"20000"});
 await until(()=>lines().length===1&&phaseOf(box)==="running",60_000);
 await Bun.sleep(1500);expect(lines()).toEqual(["old"]);
 writeFileSync(source,daemon("new",second));
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 await until(()=>lines().length===2,60_000);
 expect(lines()).toEqual(["old","new"]);
 await Bun.sleep(2500);expect(lines()).toEqual(["old","new"]);
 expect<unknown>([0,143]).toContain(await stopShim(shim));
});

test("the promote verb runs from the source entry of a checkout against a store it finds by its worktree: publish, promote, adopt, and a failed promotion exits non-zero",async()=>{
 const box=sandbox("promote-cli",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),file=join(box.entry,"native","repo"),source=join(box.base,"binary"),target=nativeTarget(),program=join(sourceDirectory,"🟨️.mjs"),calls=join(box.base,"calls.txt");
 const sources="b".repeat(64),old=reporting(null,calls,"# old"),fresh=reporting(sources,calls,"# fresh"),run=(...args:string[])=>Bun.spawnSync(["node",program,"promote",...args],{env:{...environment,SEMIO_FLEET_ENTRY_DIR:join(box.base,"no-entry")},stdout:"pipe",stderr:"pipe"});
 writeFileSync(source,old);
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const installedAt=Math.floor(statSync(file).mtimeMs);
 writeFileSync(source,fresh);expect(publishNativeV1(box.store,source,{sourceDigest:sources,publisher:"g1-m01",nowMs:installedAt+10_000})).toBe(true);
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+20_000)).toEqual({action:"none",digest:null});
 expect(run().exitCode,"no flight").toBe(2);
 expect(run("--flight","fly86").exitCode,"no store").toBe(2);
 const ran=run("--flight","fly86","--worktree",box.repo);
 expect(ran.exitCode,ran.stderr.toString()).toBe(0);
 expect(JSON.parse(ran.stdout.toString().trim())).toEqual({results:[{promoted:true,already:false,target,sha256:sha(fresh)}]});
 expect(JSON.parse(run("--flight","fly86","--store",box.store).stdout.toString().trim()).results[0].already).toBe(true);
 const staged=await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+30_000);
 expect(staged.action).toBe("staged");expect(staged.digest).toBe(sha(fresh));
 rmSync(join(box.store,"v1","native"),{recursive:true,force:true});
 expect(run("--flight","fly86","--store",box.store).exitCode,"nothing to promote").toBe(3);
});
test("a fleet machine under the native hold fetches and adopts no published binary and keeps its script daemon",async()=>{
 const daemon=(counter:string)=>`#!/bin/sh\necho x >> "${counter}"\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":true}'; exit 0; fi\nmkdir -p "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot"\nprintf '%s' "$*" > "$SEMIO_FLEET_BOOT_ROOT/native.txt"\nprintf '{"pid":%s,"waiting":false}' "$$" > "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot/ready.json"\ntrap 'exit 0' TERM INT\nwhile :; do sleep 0.1; done\n`;
 const box=sandbox("held",{store:true}),counter=join(box.base,"calls.txt"),name=`bin/repo-${nativeTarget()}${process.platform==="win32"?".exe":""}`,body=daemon(counter),digest=sha("auto-native");
 put(box.repo,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/🔣️holds.json",JSON.stringify({version:1,holds:{native:{reason:"grant",released:[]}}}));
 const shim=startShim(box,{SEMIO_FLEET_ENTRY_EARLY_MS:"200",SEMIO_FLEET_ENTRY_BACKOFF_MS:"100",SEMIO_FLEET_ENTRY_GATE_RETRY_MS:"300"});
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 await new Promise(done=>setTimeout(done,4000));
 expect([existsSync(join(box.entry,"native","repo")),existsSync(join(box.repo,"native.txt"))]).toEqual([false,false]);
 await stopShim(shim);
});
