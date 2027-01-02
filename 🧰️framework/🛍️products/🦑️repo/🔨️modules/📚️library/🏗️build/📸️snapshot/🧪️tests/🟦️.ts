import {snapshotContinuationPinV1} from "../🪪️continuation/🟦️.ts";
import {createNxAuthorizerReadSessionV1} from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import {fixtureEntryV1,makeFixtureWorkspaceV1} from "../../🏛️sealed/🧪️tests/🧫️fixtures/🟦️.ts";
import {promoteLiveTreeV1} from "../../🏛️sealed/🔁️promoter/🟦️.ts";
import {partitionGroupDigestV1,partitionGroupV1,pinPartitionCandidateV1,readPartitionPinV1,releasePartitionPinV1} from "../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import {ownedPinEnvironmentV1,pinScopeV1} from "../../🏛️sealed/🪪️pin-scope/🟦️.ts";
import {snapshotRefreshV1} from "../📌️read/🟦️.ts";
import {snapshotTestRepoV1} from "./🚪️gate/🟦️.ts";
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {appendFileSync,chmodSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,readlinkSync,realpathSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {snapshotAdmitsFirstV1,snapshotAdmissionArgumentsV1,snapshotDoorRequestV1,snapshotDoorV1,type SnapshotAdmitV1} from "../🚪️door/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import inventoryProtocol from "../📋️inventory/🔣️.json" with {type:"json"};
import sourceObservation from "../../📥️source/🔬️observation/🔣️.json" with {type:"json"};
import texts from "../📖️texts/🔣️.json" with {type:"json"};
import digestCases from "./🔣️digest.json" with {type:"json"};
import executeModes from "./execute-modes.json" with {type:"json"};
import preparationCases from "./preparation.json" with {type:"json"};
import graphCapture from "./graph-capture.json" with {type:"json"};
import progressResume from "./🔣️progress-resume.json" with {type:"json"};
import cargoInputs from "../⏩️advance/🧪️tests/🔣️cargo-inputs.json" with {type:"json"};
import {landLinkWorkspaceV1} from "../../🚉️land/🪟️overlay/🟦️.ts";
import {readSnapshotPolicyV1,snapshotCaptureV1,snapshotDigestV1,snapshotDueV1,snapshotEnumerateV1,snapshotNoticesV1,snapshotObservedFilesV1,snapshotReceiptOfV1,snapshotRunV1,validateSnapshotReceiptV1} from "../🟦️.ts";
import {snapshotLeaseTakeV1} from "../🔒️lease/🟦️.ts";
import {snapshotPruneV1,snapshotBaseV1,snapshotMachineStateUnindexedV1,snapshotTakeLaneV1} from "../🪨️lane-store/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {storeGateV1} from "../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-snap-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const read=(directory:string,file:string)=>readFileSync(join(directory,file),"utf8");
const ports=(directory:string,extra:Record<string,unknown>={})=>({repoCommand:snapshotTestRepoV1,base:join(directory,"base"),heavyMembers:["🔌️plugins"],link:async()=>{},sleep:async()=>{},...extra});
const live=(directory:string)=>{
 const root=join(directory,"live");
 write(root,"🧰️framework/a/x.ts","export const x=1;\n");
 write(root,"🧰️framework/a/y.ts","export const y=2;\n");
 write(root,"🧰️framework/target/junk.rs","junk");
 write(root,"🧰️framework/node_modules/p/index.js","dep");
 write(root,"✏️s/Cargo.toml","[workspace]\n");
 write(root,"✏️s/🔌️plugins/big.rs","heavy");
 write(root,"package.json","{}");
 return root;
};
const admitted:SnapshotAdmitV1=async(_args,_environment,body)=>body({});
const oracle=(root:string,paths:readonly string[]):string=>{
 const script="import hashlib,sys\nrows=[]\nfor p in sys.argv[2:]:\n rows.append((p,hashlib.sha256(open(sys.argv[1]+'/'+p,'rb').read()).hexdigest()))\nrows.sort()\nh=hashlib.sha256()\nfor p,d in rows:\n h.update((p+'\\0'+d+'\\n').encode())\nprint('sha256:'+h.hexdigest())";
 return spawnSync("python3",["-I","-c",script,root,...paths],{encoding:"utf8"}).stdout.trim();
};

test("the policy and every text have both languages and the closed schema accepts them",()=>{
 expect(readSnapshotPolicyV1().commands.cargo).toBe("root");
 expect(()=>readSnapshotPolicyV1({...policy,surprise:1})).toThrow("snapshot-policy-invalid");
 for(const row of Object.values(texts.messages))expect(row.en.length>0&&row.de.length>0).toBe(true);
});

test("enumeration lists the closure and leaves out target, node_modules and heavy members",scratch(directory=>{
 const root=live(directory);symlinkSync(join(directory,"nowhere"),join(root,"node_modules"));
 const found=[...snapshotEnumerateV1(root,["🔌️plugins"]).keys()].sort();
 expect(found).toEqual(["package.json","✏️s/Cargo.toml","🧰️framework/a/x.ts","🧰️framework/a/y.ts"].sort());
}));

test("fallback inventory yields to cancellation and matches the synchronous roster",scratch(async directory=>{
 const root=live(directory),heavy=["🔌️plugins"],rules=readSnapshotPolicyV1();
 for(let index=0;index<300;index++)write(root,`🧰️framework/a/${index}.ts`,"");
 const key=inventoryProtocol.definitions.Protocol.const.environment,prior=process.env[key];
 delete process.env[key];
 try{
  const expected=snapshotEnumerateV1(root,heavy,rules);
  expect(await snapshotObservedFilesV1(root,heavy,rules)).toEqual(expected);
  const cancellation=new AbortController(),reason=Error("inventory cancelled after yielding");
  const pending=snapshotObservedFilesV1(root,heavy,rules,cancellation.signal);
  setImmediate(()=>cancellation.abort(reason));
  await expect(pending).rejects.toBe(reason);
 }finally{if(prior!==undefined)process.env[key]=prior;}
}));

test("a capture copies the closure and its digest equals an independent SHA-256 over the same bytes",scratch(async directory=>{
 const root=live(directory),receipt=await snapshotCaptureV1({root,lane:"h95"},ports(directory));
 expect(receipt.consistent).toBe(true);
 expect(receipt.files).toBe(4);
 expect(validateSnapshotReceiptV1(receipt)).toEqual([]);
 expect(read(receipt.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=1;\n");
 expect(existsSync(join(receipt.snapshotRoot,"🧰️framework/target/junk.rs"))).toBe(false);
 expect(receipt.digest).toBe(oracle(root,["package.json","✏️s/Cargo.toml","🧰️framework/a/x.ts","🧰️framework/a/y.ts"]));
}));

test("graph identity matches an independent digest for fresh, unchanged and refreshed captures",scratch(async directory=>{
 const root=live(directory),request={root,lane:"graph"},options=ports(directory);
 for(const step of graphCapture.steps){
  if(step.path)write(root,step.path,step.content);
  const receipt=await snapshotCaptureV1(request,options);
  expect(receipt.graphDigest).toBe(oracle(root,graphCapture.graphPaths));
 }
}));

test.skipIf(process.platform==="win32")("capture and refresh preserve executable identity and match an independent digest",scratch(async directory=>{
 const root=live(directory),name="🧰️framework/a/"+executeModes.path,file=join(root,name),paths=["package.json","✏️s/Cargo.toml","🧰️framework/a/x.ts","🧰️framework/a/y.ts",name],options=ports(directory);
 write(root,name,executeModes.body);let previous="";
 for(const step of executeModes.steps){
  chmodSync(file,step.mode);const receipt=await snapshotCaptureV1({root,lane:"mode"},options);
  const script="import hashlib,os,stat,sys\nrows=[]\nfor p in sys.argv[2:]:\n f=os.path.join(sys.argv[1],p); d=hashlib.sha256(open(f,'rb').read()).hexdigest(); rows.append((p,d+('\\0x' if os.stat(f).st_mode & 0o111 else '')))\nh=hashlib.sha256()\nfor p,d in sorted(rows): h.update((p+'\\0'+d+'\\n').encode())\nprint('sha256:'+h.hexdigest())";
  const oracle=spawnSync("python3",["-I","-c",script,root,...paths],{encoding:"utf8"});expect(oracle.status).toBe(0);expect(receipt.digest).toBe(oracle.stdout.trim());
  expect(Boolean(lstatSync(join(receipt.snapshotRoot,name)).mode&0o111)).toBe(step.executable);if(previous)expect(receipt.digest).not.toBe(previous);previous=receipt.digest;
 }
}));

test("a modification time alone does not change the digest",scratch(async directory=>{
 const root=live(directory),first=await snapshotCaptureV1({root,lane:"a"},ports(directory));
 utimesSync(join(root,"🧰️framework/a/x.ts"),new Date(2020,1,1),new Date(2020,1,1));
 const second=await snapshotCaptureV1({root,lane:"b"},ports(directory));
 expect(second.digest).toBe(first.digest);
 write(root,"🧰️framework/a/x.ts","export const x=3;\n");
 expect((await snapshotCaptureV1({root,lane:"c"},ports(directory))).digest===first.digest).toBe(false);
 expect(snapshotDigestV1(new Map([["a","1"],["b","2"]]))).toBe(snapshotDigestV1(new Map([["b","2"],["a","1"]])));
}));

test("a refresh of the same lane copies only what changed and removes what is gone",scratch(async directory=>{
 const root=live(directory),options=ports(directory);
 await snapshotCaptureV1({root,lane:"h95"},options);
 const quiet=await snapshotCaptureV1({root,lane:"h95"},options);
 expect([quiet.copied,quiet.removed,quiet.rounds]).toEqual([0,0,1]);
 write(root,"🧰️framework/a/x.ts","export const x=9;\n");rmSync(join(root,"🧰️framework/a/y.ts"));write(root,"🧰️framework/a/z.ts","z");
 const changed=await snapshotCaptureV1({root,lane:"h95"},options);
 expect([changed.copied,changed.removed]).toEqual([2,1]);
 expect(existsSync(join(changed.snapshotRoot,"🧰️framework/a/y.ts"))).toBe(false);
 expect(read(changed.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=9;\n");
}));

for(const row of progressResume.cases)test(`keeps each completed source copy recoverable when interrupted ${row.name}`,scratch(async directory=>{
 const root=live(directory),options=ports(directory),request={root,lane:"resume"};
 const progress=join(options.base,request.lane+".progress.jsonl"),manifest=join(options.base,request.lane+".manifest.json");
 const journal=():string[]=>existsSync(progress)?readFileSync(progress,"utf8").trim().split("\n").filter(Boolean).map(line=>JSON.parse(line)[0]):[];
 const suffix=readSnapshotPolicyV1().storage.lockSuffix,lock=join(options.base,request.lane+suffix);
 const release=await snapshotLeaseTakeV1(options.base,request.lane,suffix);
 expect(release).toBeDefined();
 try{
  const completed:string[]=[];
  await expect(snapshotCaptureV1(request,{...options,afterCopy(path){
   if(completed.length+1===row.interruptAt){
    expect(readdirSync(lock).some(name=>name.startsWith("entries-")&&existsSync(join(lock,name,"capture.db")))).toBe(true);
    expect(journal()).toEqual(completed);
    expect(existsSync(progress)).toBe(row.recorded>0);
    throw Error("interrupt source capture");
   }
   completed.push(path);
  }})).rejects.toThrow("interrupt source capture");
  expect(readdirSync(lock).filter(name=>name.startsWith("entries-"))).toEqual([]);
  expect(JSON.parse(readFileSync(manifest,"utf8")).open).toBe(true);
  expect(journal()).toEqual(completed);
  if(completed[0])write(root,completed[0],"edited across the interruption");
  const resumed=await snapshotCaptureV1(request,options);
  expect(resumed.consistent).toBe(true);
  expect(resumed.copied).toBe(row.expectedCopies);
  expect(resumed.digest).toBe(oracle(root,progressResume.paths));
  expect(existsSync(progress)).toBe(false);
  expect(readdirSync(lock).filter(name=>name.startsWith("entries-"))).toEqual([]);
 }finally{release?.();}
}));

test("a local-only capture restores an unchanged file missing from its prior physical cut",scratch(async directory=>{
 const root=live(directory),options=ports(directory),request={root,lane:"local"};
 const first=await snapshotCaptureV1(request,options);
 rmSync(join(first.snapshotRoot,"🧰️framework/a"),{recursive:true});
 rmSync(join(root,"🧰️framework/a/y.ts"));
 const captured=await snapshotCaptureV1(request,options);
 const files=["package.json","✏️s/Cargo.toml","🧰️framework/a/x.ts"];
 expect(captured.consistent).toBe(true);
 expect([captured.files,captured.copied,captured.removed]).toEqual([3,1,1]);
 expect(captured.digest).toBe(oracle(captured.snapshotRoot,files));
 expect(captured.digest).toBe(oracle(root,files));
}));

test("a settling lane retains its sealed comparison through source reversals and releases it on error",scratch(async directory=>{
 const root=live(directory),options=ports(directory),lane="rounds",request={root,lane};
 await snapshotCaptureV1(request,options);
 const saved=join(directory,"saved"),original=join(root,"package.json");
 const {renameSync}=await import("node:fs");
 renameSync(original,saved);write(root,"package.json","intermediate");
 const compare=join(options.base,lane+policy.storage.lockSuffix,"comparison");
 const receipt=await snapshotCaptureV1(request,{...options,beforeRound(round){
  if(round===2){
   expect(JSON.parse(readFileSync(compare,"utf8")).open).toBe(false);
   rmSync(original);renameSync(saved,original);
  }
 }});
 expect(receipt.consistent).toBe(true);
 expect(receipt.rounds).toBe(3);
 expect(receipt.copied).toBe(2);
 expect(receipt.digest).toBe(oracle(root,["package.json","✏️s/Cargo.toml","🧰️framework/a/x.ts","🧰️framework/a/y.ts"]));
 expect(existsSync(compare)).toBe(false);
 write(root,"package.json","interrupted");
 await expect(snapshotCaptureV1(request,{...options,beforeRound(round){if(round===2)throw Error("interrupt");}})).rejects.toThrow("interrupt");
 expect(existsSync(compare)).toBe(false);
 expect((await snapshotCaptureV1(request,options)).consistent).toBe(true);
}));

test("an edit while a file is copied is never torn: the copy is retried and the final cut equals the live tree",scratch(async directory=>{
 const root=live(directory);let fired=false;
 const receipt=await snapshotCaptureV1({root,lane:"h95"},ports(directory,{afterCopy:(path:string)=>{if(path==="🧰️framework/a/x.ts"&&!fired){fired=true;write(root,"🧰️framework/a/x.ts","export const x=2222;\n");}}}));
 expect(fired).toBe(true);
 expect(receipt.consistent).toBe(true);
 expect(read(receipt.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=2222;\n");
 expect(receipt.digest).toBe(oracle(root,["package.json","✏️s/Cargo.toml","🧰️framework/a/x.ts","🧰️framework/a/y.ts"]));
}));

test("a snapshot copy yields to cancellation before copying the rest of the closure",scratch(async directory=>{
 const root=live(directory),controller=new AbortController();
 const extraFiles=512;
 for(let index=0;index<extraFiles;index++)write(root,`🧰️framework/batch/file-${index}.ts`,"export {};\n");
 let copies=0;
 await expect(snapshotCaptureV1({root,lane:"cancel-copy"},ports(directory,{signal:controller.signal,afterCopy:()=>{
  if(++copies===1)setImmediate(()=>controller.abort(Error("cancel after the first copy")));
 }}))).rejects.toThrow("cancel after the first copy");
 expect(copies).toBeGreaterThan(0);
 expect(copies).toBeLessThan(extraFiles);
}));

test("an edit between rounds is picked up by the next round and the cut ends consistent",scratch(async directory=>{
 const root=live(directory);
 const receipt=await snapshotCaptureV1({root,lane:"h95"},ports(directory,{beforeRound:(round:number)=>{if(round===2)write(root,"🧰️framework/a/y.ts","export const y=77;\n");}}));
 expect(receipt.rounds).toBe(3);
 expect(receipt.consistent).toBe(true);
 expect(read(receipt.snapshotRoot,"🧰️framework/a/y.ts")).toBe("export const y=77;\n");
}));

test("peers that never stop editing end the capture after the declared rounds with an inconsistent receipt and examples, never a failure",scratch(async directory=>{
 const root=live(directory);let counter=0;
 const receipt=await snapshotCaptureV1({root,lane:"h95"},ports(directory,{beforeRound:()=>{write(root,"🧰️framework/a/x.ts",`export const x=${++counter};\n`);}}));
 expect(receipt.rounds).toBe(policy.capture.maximumRounds);
 expect(receipt.consistent).toBe(false);
 expect(receipt.moved).toEqual(["🧰️framework/a/x.ts"]);
 expect(validateSnapshotReceiptV1(receipt)).toEqual([]);
 const lines=snapshotNoticesV1(receipt,["en","de"]);
 expect(lines[0]).toContain("kept editing");expect(lines[1]).toContain("weiter bearbeiteten");
}));

test("a required fresh snapshot that never settles stops the command in both languages",scratch(async directory=>{
 const root=live(directory),lines:string[]=[];let counter=0,at=Date.now();
 const run=snapshotRunV1({root,cwd:root,operation:["cargo"],mode:"root",entry:join(root,"repo.mjs"),arguments:["cargo","--","check"],environment:{SEMIO_SOURCE_SNAPSHOT_FRESH:"1"} as NodeJS.ProcessEnv,lane:"h95"},ports(directory,{now:()=>at,sleep:async()=>{at+=60000;},notice:(line:string)=>lines.push(line),beforeRound:()=>{write(root,"🧰️framework/a/x.ts",`export const x=${++counter};\n`);}}));
 const error=await run.catch(value=>value) as Error&{code:string};
 expect(error.code).toBe("BUILD_SNAPSHOT_MODULE_UNSETTLED");
 expect(error.message).toContain("cannot be sealed");expect(error.message).toContain("nicht versiegelt werden");
 expect(lines.some(line=>line.includes("runs on the live tree"))).toBe(false);
}));

test("an edit after the capture never reaches the snapshot",scratch(async directory=>{
 const root=live(directory),receipt=await snapshotCaptureV1({root,lane:"h95"},ports(directory));
 write(root,"🧰️framework/a/x.ts","export const x=4242;\n");rmSync(join(root,"🧰️framework/a/y.ts"));
 expect(read(receipt.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=1;\n");
 expect(existsSync(join(receipt.snapshotRoot,"🧰️framework/a/y.ts"))).toBe(true);
}));

test("an absolute link into the live tree is bound to the snapshot, other links stay as they are",scratch(async directory=>{
 const root=live(directory);
 symlinkSync(join(root,"🧰️framework/a/x.ts"),join(root,"🧰️framework/a/inside.ts"));
 const outside=join(directory,"outside.txt");writeFileSync(outside,"outside");symlinkSync(outside,join(root,"🧰️framework/a/outside.ts"));
 const receipt=await snapshotCaptureV1({root,lane:"h95"},ports(directory));
 expect(readlinkSync(join(receipt.snapshotRoot,"🧰️framework/a/inside.ts"))).toBe(join(receipt.snapshotRoot,"🧰️framework/a/x.ts"));
 expect(readlinkSync(join(receipt.snapshotRoot,"🧰️framework/a/outside.ts"))).toBe(outside);
}));

test("a crashed capture (manifest left open) is rebuilt from scratch",scratch(async directory=>{
 const root=live(directory),options=ports(directory),first=await snapshotCaptureV1({root,lane:"h95"},options);
 write(join(directory,"base"),"h95.manifest.json",JSON.stringify({version:1,open:true,entries:{}}));
 write(first.snapshotRoot,"🧰️framework/stale.ts","stale");
 const again=await snapshotCaptureV1({root,lane:"h95"},options);
 expect(existsSync(join(again.snapshotRoot,"🧰️framework/stale.ts"))).toBe(false);
 expect(again.digest).toBe(first.digest);
}));

test("which commands run on a snapshot: root unset or with MODE=on, digest for the others unset or with MODE=digest, never inside a run or when off",()=>{
 expect(snapshotDueV1(["cargo","--","check"],{})).toBe("root");
 expect(snapshotDueV1(["run","p:build"],{})).toBe("digest");
 expect(snapshotDueV1(["cargo","--","check"],{SEMIO_SOURCE_SNAPSHOT_MODE:"digest"})).toBe("digest");
 expect(snapshotDueV1(["cargo","--","check"],{SEMIO_SOURCE_SNAPSHOT_MODE:"on"})).toBe("root");
 expect(snapshotDueV1(["test-file","a.ts"],{SEMIO_SOURCE_SNAPSHOT_MODE:"on"})).toBe("root");
 expect(snapshotDueV1(["run","p:build"],{SEMIO_SOURCE_SNAPSHOT_MODE:"on"})).toBe("digest");
 expect(snapshotDueV1(["fleet","status"],{SEMIO_SOURCE_SNAPSHOT_MODE:"on"})).toBeUndefined();
 expect(snapshotDueV1(["land","check"],{})).toBeUndefined();
 for(const operation of [["test-file","--dry-run","a.ts"],["typecheck","--dry-run"],["run","--dry-run","p:build"],["cargo","--","publish","--dry-run"]])expect(snapshotDueV1(operation,{SEMIO_SOURCE_SNAPSHOT_MODE:"on"}),operation.join(" ")).toBeUndefined();
 expect(snapshotDueV1(["cargo","check"],{SEMIO_SOURCE_SNAPSHOT:"sha256:x",SEMIO_SOURCE_SNAPSHOT_MODE:"on"})).toBeUndefined();
 expect(snapshotDueV1(["cargo","check"],{SEMIO_SCRIPT_PROCESS_INVOCATION:"issued",SEMIO_SOURCE_SNAPSHOT_MODE:"on"})).toBeUndefined();
 expect(snapshotDueV1(["cargo","check"],{SEMIO_SOURCE_SNAPSHOT_MODE:"off"})).toBeUndefined();
 expect(snapshotDueV1(["cargo","--help"],{SEMIO_SOURCE_SNAPSHOT_MODE:"on"})).toBeUndefined();
});

test("a lane another live command holds yields the first free numbered lane of the pool (reused by the next command), the pid lane only when all are held, a dead owner's lock is taken over",scratch(async directory=>{
 const base=join(directory,"base"),first=await snapshotTakeLaneV1(base,"h95");
 expect([first.lane,first.busy]).toEqual(["h95",false]);
 const second=await snapshotTakeLaneV1(base,"h95",policy as never,process.pid+0);
 expect(second.busy).toBe(false);
 const other=spawnSync(process.execPath,["-e","setTimeout(()=>{},1500)"],{timeout:1}).pid;
 write(join(base,"dead.lock"),"owner","999999");
 write(join(base,"dead.lock"),"started-at",String(Date.now()-3600_000));
 const dead=await snapshotTakeLaneV1(base,"dead");expect(dead.busy).toBe(false);dead.release();
 write(join(base,"live.lock"),"owner",String(process.ppid));
 const busy=await snapshotTakeLaneV1(base,"live");
 expect(busy.busy).toBe(true);expect(busy.lane).toBe("live-2");busy.release();
 write(join(base,"live-2.lock"),"owner",String(process.ppid));
 const third=await snapshotTakeLaneV1(base,"live");
 expect(third.lane).toBe("live-3");third.release();
 rmSync(join(base,"live-2.lock"),{recursive:true,force:true});
 const again=await snapshotTakeLaneV1(base,"live");
 expect(again.lane).toBe("live-2");again.release();
 const small={...policy,storage:{...policy.storage,maximumLanes:2}} as never;
 write(join(base,"tiny.lock"),"owner",String(process.ppid));write(join(base,"tiny-2.lock"),"owner",String(process.ppid));
 const tiny=await snapshotTakeLaneV1(base,"tiny",small);expect(tiny.lane).toBe(`tiny-${process.pid}`);tiny.release();
 write(join(base,`tiny-${process.pid}.lock`),"owner",String(process.ppid));
 await expect(snapshotTakeLaneV1(base,"tiny",small)).rejects.toThrow("snapshot-lane-busy");
 expect(readFileSync(join(base,`tiny-${process.pid}.lock`,"owner"),"utf8")).toBe(String(process.ppid));
 busy.release();second.release();first.release();
 expect(other===undefined||typeof other==="number").toBe(true);
}));

test("among the free lanes the one pinned at the newest generation wins, so a refresh replays the log instead of cloning a cold lane whole; lanes without a pin keep the numbered order",scratch(async directory=>{
 const base=join(directory,"base");
 await Bun.write(join(base,"pool.lane.json"),JSON.stringify({generation:2,cutGeneration:2}));
 await Bun.write(join(base,"pool-3.lane.json"),JSON.stringify({generation:9,cutGeneration:9}));
 await Bun.write(join(base,"pool-4.lane.json"),"{torn");
 const best=await snapshotTakeLaneV1(base,"pool");
 expect([best.lane,best.busy]).toEqual(["pool-3",true]);
 best.release();
 write(join(base,"pool-3.lock"),"owner",String(process.ppid));
 const next=await snapshotTakeLaneV1(base,"pool");
 expect(next.lane).toBe("pool");next.release();
 write(join(base,"pool.lock"),"owner",String(process.ppid));
 const cold=await snapshotTakeLaneV1(base,"pool");
 expect(cold.lane).toBe("pool-2");cold.release();
 const fresh=await snapshotTakeLaneV1(join(directory,"empty"),"pool");
 expect([fresh.lane,fresh.busy]).toEqual(["pool",false]);fresh.release();
}));

test("old unheld snapshots are pruned, held and young ones stay",scratch(async directory=>{
 const base=join(directory,"base");
 for(const name of ["old","young","held",policy.incremental.lane]){write(base,`${name}/f`,"1");write(base,`${name}.manifest.json`,"{}");}
 write(base,"held.lock/owner",String(process.pid));
 const old=new Date(Date.now()-48*3600_000);utimesSync(join(base,"old.manifest.json"),old,old);utimesSync(join(base,"held.manifest.json"),old,old);utimesSync(join(base,policy.incremental.lane+".manifest.json"),old,old);
 expect(await snapshotPruneV1(base,Date.now())).toEqual(["old"]);
 expect(existsSync(join(base,"held"))).toBe(true);expect(existsSync(join(base,"young"))).toBe(true);expect(existsSync(join(base,"old"))).toBe(false);expect(existsSync(join(base,policy.incremental.lane))).toBe(true);
}));

test("a pruned lane is retired in constant time: its name is free at once, the tree is deleted by a detached process, and the command that pruned does not wait for it",scratch(async directory=>{
 const base=join(directory,"base");
 for(let index=0;index<300;index++)write(base,`old/d${index%10}/f${index}`,"1");
 write(base,"old.manifest.json","{}");
 const old=new Date(Date.now()-48*3600_000);utimesSync(join(base,"old.manifest.json"),old,old);
 expect(await snapshotPruneV1(base,Date.now())).toEqual(["old"]);
 expect(existsSync(join(base,"old")),"the name is free immediately").toBe(false);
 const gone=()=>!readdirSync(base).some(name=>name.startsWith(".retire-"));
 for(let waited=0;waited<150&&!gone();waited++)await new Promise(done=>setTimeout(done,100));
 expect(gone(),"the detached process removed the retired tree").toBe(true);
}));

const entry=`import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const text=()=>readFileSync(join(process.cwd(),"a","x.ts"),"utf8");
const first=text();
await new Promise(done=>setTimeout(done,700));
writeFileSync(process.env.PROBE,JSON.stringify({cwd:process.cwd(),first,second:text(),gate:process.env.SEMIO_TEST_SNAPSHOT_GATE,marker:process.env.SEMIO_SOURCE_SNAPSHOT,live:process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT,receipt:process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT,args:process.argv.slice(2)}));
process.exit(7);
`;

test("root mode runs the whole command in a child on the snapshot while a peer edits the live tree: no restart, the child's exit code, the digest in its environment",scratch(async directory=>{
 const root=live(directory),probe=join(directory,"probe.json"),lines:string[]=[];
 write(root,"repo.mjs",entry);
 const environment={...process.env,PROBE:probe} as NodeJS.ProcessEnv;
 delete environment.SEMIO_SOURCE_SNAPSHOT;delete environment.SEMIO_LANGUAGE;
 setTimeout(()=>write(root,"🧰️framework/a/x.ts","export const x=EDITED;\n"),250);
 const outcome=await snapshotRunV1({root,cwd:join(root,"🧰️framework"),operation:["cargo"],mode:"root",entry:join(root,"repo.mjs"),arguments:["cargo","--","check"],environment,lane:"h95"},ports(directory,{notice:(line:string)=>lines.push(line)}));
 expect(outcome.kind).toBe("spawned");
 if(outcome.kind!=="spawned")return;
 expect(outcome.code).toBe(7);
 expect(await snapshotRefreshV1(environment)).toBeUndefined();
 const seen=JSON.parse(readFileSync(probe,"utf8"));
 expect(seen.gate).toBe(outcome.receipt.snapshotRoot);
 expect(seen.first).toBe("export const x=1;\n");
 expect(seen.second).toBe("export const x=1;\n");
 expect(read(root,"🧰️framework/a/x.ts")).toBe("export const x=EDITED;\n");
 expect(realpathSync(seen.cwd).startsWith(realpathSync(outcome.receipt.snapshotRoot))).toBe(true);
 expect(seen.cwd.endsWith("🧰️framework")).toBe(true);
 expect(seen.marker).toBe(outcome.receipt.digest);expect(seen.live).toBe(root);
 expect(seen.args).toEqual(["cargo","--","check"]);
 expect(snapshotReceiptOfV1({SEMIO_SOURCE_SNAPSHOT_RECEIPT:seen.receipt})?.digest).toBe(outcome.receipt.digest);
 expect(lines.some(line=>line.includes("Source snapshot sha256:"))&&lines.some(line=>line.includes("Quelltext-Momentaufnahme sha256:"))).toBe(true);
 expect(lines.at(-1)).toContain("Das Ergebnis gehört zur Quelltext-Momentaufnahme");
}));

test("a cancelled root run (the child ends with 130) never judges the live tree: the drift is not reported and the cancelled notice is",scratch(async directory=>{
 const root=live(directory),lines:string[]=[];
 write(root,"repo.mjs",entry.replace("process.exit(7)","process.exit(130)"));
 const environment={...process.env,PROBE:join(directory,"probe.json")} as NodeJS.ProcessEnv;
 delete environment.SEMIO_SOURCE_SNAPSHOT;delete environment.SEMIO_LANGUAGE;
 setTimeout(()=>write(root,"🧰️framework/a/x.ts","export const x=EDITED;\n"),250);
 const outcome=await snapshotRunV1({root,cwd:join(root,"🧰️framework"),operation:["cargo"],mode:"root",entry:join(root,"repo.mjs"),arguments:["cargo","--","check"],environment,lane:"h96"},ports(directory,{notice:(line:string)=>lines.push(line)}));
 expect(outcome.kind).toBe("spawned");
 if(outcome.kind!=="spawned")return;
 expect(outcome.code).toBe(130);
 expect(lines.some(line=>line.includes("changed on the live tree while it ran")||line.includes("are unchanged on the live tree")),lines.join("\n")).toBe(false);
 expect(lines.some(line=>line.includes("The command was cancelled: its result is not compared"))&&lines.some(line=>line.includes("sein Ergebnis wird nicht mit dem lebenden Baum abgeglichen")),lines.join("\n")).toBe(true);
}));

test("a successful root run whose live tree drifted stays exit 0 and prints the drift verdict in both languages",scratch(async directory=>{
 const root=live(directory),lines:string[]=[];
 write(root,"repo.mjs",entry.replace("process.exit(7)","process.exit(0)"));
 const environment={...process.env,PROBE:join(directory,"probe.json")} as NodeJS.ProcessEnv;
 delete environment.SEMIO_SOURCE_SNAPSHOT;delete environment.SEMIO_LANGUAGE;
 setTimeout(()=>write(root,"🧰️framework/a/x.ts","export const x=EDITED;\n"),250);
 const outcome=await snapshotRunV1({root,cwd:join(root,"🧰️framework"),operation:["cargo"],mode:"root",entry:join(root,"repo.mjs"),arguments:["cargo","--","check"],environment,lane:"h95"},ports(directory,{notice:(line:string)=>lines.push(line)}));
 expect(outcome.kind).toBe("spawned");
 if(outcome.kind!=="spawned")return;
 expect(outcome.code).toBe(0);
 expect(lines.some(line=>line.includes("changed on the live tree while it ran"))&&lines.some(line=>line.includes("im lebenden Baum während des Laufs")),lines.join("\n")).toBe(true);
}));

test("digest mode keeps the command in this process and binds it to the digest",scratch(async directory=>{
 const root=live(directory),environment:NodeJS.ProcessEnv={SEMIO_LANGUAGE:"en"},notices:string[]=[];
 const testPolicy={...policy,ledger:{...policy.ledger,exitJudgeMinimumSeconds:0}};
 const outcome=await snapshotRunV1({root,cwd:root,operation:["run"],mode:"digest",entry:join(root,"repo.mjs"),arguments:[],environment,lane:"h95"},ports(directory,{notice:(line:string)=>{notices.push(line);}}),testPolicy);
 expect(outcome.kind).toBe("inline");
 if(outcome.kind!=="inline"||!outcome.finish)throw Error("digest command needs a completion hook");
 const lock=join(directory,"base","h95.lock");expect(existsSync(lock)).toBe(true);
 const changed="🧰️framework/a/x.ts";
 write(root,changed,"export const x=42;\n");
 await outcome.finish();
 expect(notices.find(line=>line.includes("The graph used a planning snapshot."))).toContain(`starting with ${changed}. The command ran in the live checkout.`);
 expect(existsSync(lock)).toBe(false);
 expect(environment.SEMIO_SOURCE_SNAPSHOT).toBe(outcome.receipt?.digest);
 expect(snapshotDueV1(["cargo"],{...environment,SEMIO_SOURCE_SNAPSHOT_MODE:"on"})).toBeUndefined();
}));

test("an explicit digest without a journal never copies a new local snapshot",scratch(async directory=>{
 for(const row of digestCases){
  const isolated=join(directory,row.id),root=live(isolated),environment:NodeJS.ProcessEnv={...row.environment},notices:string[]=[];
  const result=await snapshotRunV1({root,cwd:root,operation:["run"],mode:"digest",entry:join(root,"repo.mjs"),arguments:[],environment,lane:"local"},ports(isolated,{notice:(line:string)=>notices.push(line)}));
  expect(result.kind).toBe("inline");
  expect(Boolean(result.receipt),row.id).toBe(row.captures);
  expect(existsSync(join(isolated,"base")),row.id).toBe(row.captures);
  if(result.receipt)expect(result.receipt.digest).toBe(oracle(root,["package.json","✏️s/Cargo.toml","🧰️framework/a/x.ts","🧰️framework/a/y.ts"]));
  else expect(notices).toContain(texts.messages["base.absent"].en);
 }
}));

test("absolute Cargo manifest arguments are rebound to the same captured file in both option forms",scratch(async directory=>{
 const root=live(directory),probe=join(directory,"probe.json"),script=join(root,"repo.mjs");
 write(root,cargoInputs.manifest,(cargoInputs.before as Record<string,string>)[cargoInputs.manifest]);
 write(root,"repo.mjs",`import {readFileSync,writeFileSync} from "node:fs";
const args=process.argv.slice(2),flag=args.indexOf("--manifest-path");
const manifest=flag<0?args.find(arg=>arg.startsWith("--manifest-path=")).slice(16):args[flag+1];
writeFileSync(process.env.PROBE,JSON.stringify({manifest,bytes:readFileSync(manifest,"utf8"),args,root:process.env.SEMIO_WORKSPACE_ROOT}));
`);
 for(const form of cargoInputs.manifestOptions){
  const manifest=join(root,cargoInputs.manifest),flags=form==="split"?["--manifest-path",manifest]:["--manifest-path="+manifest];
  const typed=["repo","cargo","--","test",...flags],request=snapshotDoorRequestV1(root,typed,["cargo"],{...process.env,PROBE:probe},"root",script,root);
  const outcome=await snapshotRunV1({...request,lane:"cargo"},ports(directory,{repoCommand:undefined,notice:()=>{}}));
  expect(outcome.kind).toBe("spawned");
  if(outcome.kind!=="spawned")continue;
  expect(outcome.code).toBe(0);
  const seen=JSON.parse(readFileSync(probe,"utf8"));
  expect(seen.root).toBe(outcome.receipt.snapshotRoot);
  expect(seen.manifest).toBe(join(outcome.receipt.snapshotRoot,cargoInputs.manifest));
  expect(seen.bytes).toBe((cargoInputs.before as Record<string,string>)[cargoInputs.manifest]);
  expect(seen.args.slice(0,4)).toEqual(typed.slice(0,4));
 }
}));

test("a capture that fails is announced in both languages and the command runs live",scratch(async directory=>{
 const lines:string[]=[],outcome=await snapshotRunV1({root:join(directory,"nothing"),cwd:directory,operation:["cargo"],mode:"root",entry:"x",arguments:[],environment:{},lane:"h95"},{base:join("/dev/null","x"),heavyMembers:[],notice:line=>lines.push(line)});
 expect(outcome.kind).toBe("inline");
 expect(lines.some(line=>line.includes("runs on the live tree"))&&lines.some(line=>line.includes("lebenden Baum"))).toBe(true);
}));

test("the workspace link step of the land overlay serves the snapshot: cache mirrored as real folders, sources are real files and never links into the live tree, repeatable",scratch(async directory=>{
 const root=live(directory);
 write(root,".cache/a/b/c/data.bin","1");
 const receipt=await snapshotCaptureV1({root,lane:"h95"},ports(directory,{heavyMembers:["node_modules"]}));
 await landLinkWorkspaceV1(root,receipt.snapshotRoot);
 await landLinkWorkspaceV1(root,receipt.snapshotRoot);
 expect(lstatSync(join(receipt.snapshotRoot,".cache")).isDirectory()).toBe(true);
 expect(lstatSync(join(receipt.snapshotRoot,".cache/a/b/c")).isSymbolicLink()||lstatSync(join(receipt.snapshotRoot,".cache/a/b")).isDirectory()).toBe(true);
 expect(lstatSync(join(receipt.snapshotRoot,"✏️s/🔌️plugins")).isSymbolicLink()).toBe(false);
 expect(read(receipt.snapshotRoot,"✏️s/🔌️plugins/big.rs")).toBe("heavy");
 expect(read(receipt.snapshotRoot,"✏️s/Cargo.toml")).toBe("[workspace]\n");
}));

test("the door passes the command line to the snapshot child as typed, the leading `repo` included",()=>{
 const typed=["repo","run","@semio-tech/framework-os-dev:test","--","a.test.ts"],request=snapshotDoorRequestV1("/w",typed,["run",typed[2]!,"--",typed[4]!],{},"root","/w/e.ts","/w");
 expect(request.arguments).toEqual(typed);
 expect(snapshotDoorRequestV1("/w",["repo","cargo","--","check"],["cargo","--","check"],{},"root","/w/e.ts","/w").arguments).toEqual(["repo","cargo","--","check"]);
});

test("the root snapshot waits for live edit health before capturing and shares the wait with its child",async()=>{
 const entered=Promise.withResolvers<void>(),healed=Promise.withResolvers<void>(),observed:string[]=[];
 const command=["cargo","--","check"],environment={};
 const running=snapshotDoorV1(process.cwd(),["repo",...command],command,environment,undefined,{
  admit:admitted,
  wait:async input=>{
   expect(input.operation).toBe("cargo");
   expect(input.signal?.aborted).toBe(false);
   observed.push("waiting");entered.resolve();
   await healed.promise;
   input.environment.SEMIO_EDIT_HEALTH_WAITED="1";
   observed.push("healthy");
   return "healthy";
  },
  capture:async request=>{
   expect(request.environment.SEMIO_EDIT_HEALTH_WAITED).toBe("1");
   observed.push("capture");
   return {kind:"inline"};
  },
 });
 await entered.promise;
 try{expect(observed).toEqual(["waiting"]);}finally{healed.resolve();}
 await running;
 expect(observed).toEqual(["waiting","healthy","capture"]);
 const interrupted=await snapshotDoorV1(process.cwd(),["repo",...command],command,{},undefined,{
  admit:admitted,
  wait:async()=>{(process.listeners("SIGINT").at(-1) as (signal:string)=>void)("SIGINT");return "cancelled";},
  capture:async()=>{throw Error("cancelled snapshot capture started");},
 });
 expect(interrupted).toBe(130);
});

test("an admission that never ran the body because another agent's identical shared run served it ends with that run's exit and a bilingual notice instead of crashing",async()=>{
 const command=["cargo","--store=shared","--","check"],write=process.stderr.write.bind(process.stderr);
 for(const [exit,expected] of [["ok",0],["failed",1],["cancelled",130]] as const){
  const lines:string[]=[];let captured=false;
  process.stderr.write=((chunk:string|Uint8Array)=>{lines.push(String(chunk));return true;}) as typeof process.stderr.write;
  try{
   const code=await snapshotDoorV1(process.cwd(),["repo",...command],command,{},undefined,{
    admit:async()=>({kind:"joined",exit,jobId:"job-7"}),
    capture:async()=>{captured=true;return {kind:"inline"};},
   });
   expect(code).toBe(expected);
   expect(captured).toBe(false);
  }finally{process.stderr.write=write;}
  const text=lines.join("");
  expect(text).toContain("job-7");expect(text).toContain("Der identische Lauf");expect(text).toContain("identical run");expect(text).toContain(exit);
 }
});

test("the root snapshot of a full-route command is captured after the capacity admission, so it holds a file edited while the command queued",scratch(async directory=>{
 const root=live(directory),command=["cargo","--","check"],events:string[]=[],stopped=new AbortController();
 let seen="",gave:unknown;
 const code=await snapshotDoorV1(root,["repo",...command],command,{},undefined,{
  admit:async(args,_environment,body,admission)=>{
   expect(args).toEqual(command);expect(admission.repositoryRoot).toBe(root);
   events.push("queued");write(root,"🧰️framework/a/x.ts","export const x=99;\n");events.push("edited");
   const result=await body({handle:{preempted:stopped.signal}});events.push("released");return result;
  },
  wait:async()=>{events.push("health");return "healthy";},
  capture:async(request,received)=>{
   events.push("capture");gave=received?.stop;
   const receipt=await snapshotCaptureV1({root:request.root,lane:"h95"},ports(directory));
   seen=read(receipt.snapshotRoot,"🧰️framework/a/x.ts");
   return {kind:"spawned",code:7,receipt};
  },
 });
 expect(code).toBe(7);
 expect(events).toEqual(["queued","edited","health","capture","released"]);
 expect(seen).toBe("export const x=99;\n");
 expect(gave).toBe(stopped.signal);
}));

test("a preempted admission captures again from the tree of the new admission",scratch(async directory=>{
 const root=live(directory),command=["cargo","--","check"],seen:string[]=[];
 await snapshotDoorV1(root,["repo",...command],command,{},undefined,{
  admit:async(_args,_environment,body)=>{await body({});write(root,"🧰️framework/a/x.ts","export const x=2;\n");return body({});},
  wait:async()=>"healthy",
  capture:async request=>{const receipt=await snapshotCaptureV1({root:request.root,lane:"h95"},ports(directory));seen.push(read(receipt.snapshotRoot,"🧰️framework/a/x.ts"));return {kind:"inline"};},
 });
 expect(seen).toEqual(["export const x=1;\n","export const x=2;\n"]);
}));

test("a wait that the capacity admission cancelled captures nothing and ends with the distinct bilingual outcome, never with the 130 of an interrupt",async()=>{
 const command=["cargo","--","check"],write=process.stderr.write.bind(process.stderr),lines:string[]=[];
 process.stderr.write=((chunk:string|Uint8Array)=>{lines.push(String(chunk));return true;}) as typeof process.stderr.write;
 let code:number|undefined;
 try{code=await snapshotDoorV1(process.cwd(),["repo",...command],command,{},undefined,{
  admit:async(_args,_environment,body)=>{const aborted=new AbortController();aborted.abort();return body({signal:aborted.signal});},
  wait:async input=>input.signal?.aborted?"cancelled":"healthy",
  capture:async()=>{throw Error("captured after a cancelled admission");},
 });}finally{process.stderr.write=write;}
 const{EDIT_HEALTH_POLICY_V1:policy}=await import("../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/🟦️.ts");
 expect(code).toBe(policy.cancelledExitCode);expect(code).not.toBe(130);
 const text=lines.join("");expect(text).toContain("capacity admission");expect(text).toContain("Kapazitätszulassung");expect(text).toContain(`${policy.switchVariable}=off`);
});

test("a wait that ran into its limit goes on and captures",async()=>{
 const command=["cargo","--","check"];let captured=false;
 const code=await snapshotDoorV1(process.cwd(),["repo",...command],command,{},undefined,{admit:admitted,wait:async()=>"gave-up",capture:async()=>{captured=true;return {kind:"spawned",code:0} as never;}});
 expect(captured).toBe(true);expect(code).toBe(0);
});

test("only a root command of the full route waits for admission before its capture",()=>{
 expect(snapshotAdmitsFirstV1(["cargo","--","check"],"root")).toBe(true);
 for(const light of ["test-file","test","typecheck"])expect(snapshotAdmitsFirstV1([light,"a.ts"],"root")).toBe(false);
 expect(snapshotAdmitsFirstV1(["run","@x/p:build"],"digest")).toBe(false);
 expect(snapshotAdmissionArgumentsV1(["repo","cargo","--","check"])).toEqual(["cargo","--","check"]);
});

test("the root snapshot waits for an unrelated broken lane when no reach is proven",async()=>{
 const {waitForHealthyTreeV1}=await import("../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts");
 const {foldEditHealthV1}=await import("../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/🟦️.ts");
 let reads=0,captured=false,clock=1000;
 const broken=foldEditHealthV1(undefined,"m1","typescript",{status:"broken",files:["unrelated/a.ts"]},"H1",clock);
 const command=["cargo","--","check"];
 await snapshotDoorV1(process.cwd(),["repo",...command],command,{},undefined,{
  admit:admitted,
  wait:input=>waitForHealthyTreeV1({...input,read:async()=>reads++===0?[broken]:[],now:()=>clock,sleep:async milliseconds=>{expect(captured).toBe(false);clock+=milliseconds;},say:()=>{}}),
  capture:async()=>{captured=true;return {kind:"inline"};},
 });
 expect(reads).toBe(2);expect(captured).toBe(true);
});

test("the root snapshot applies the exact offline workspace lock scope before marking the wait",scratch(async directory=>{
 const {waitForHealthyTreeV1}=await import("../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts");
 const {foldEditHealthV1}=await import("../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/🟦️.ts");
 const root=live(directory),manifest=join(root,"Cargo.toml"),command=["cargo","--store=shared","--","update","--workspace","--offline","--manifest-path",manifest];writeFileSync(manifest,"[workspace]\nmembers=[]\n");
 let reads=0,captured=false;const environment:NodeJS.ProcessEnv={},broken=foldEditHealthV1(undefined,"m1","typescript",{status:"broken",files:["unrelated/a.ts"]},"H1",1000);
 await snapshotDoorV1(root,["repo",...command],command,environment,undefined,{admit:admitted,wait:input=>waitForHealthyTreeV1({...input,read:async()=>{reads++;return [broken];},now:()=>1000,sleep:async()=>{throw Error("unexpected unrelated wait");},say:()=>{}}),capture:async()=>{captured=true;return {kind:"inline"};}});
 expect(reads).toBe(1);expect(captured).toBe(true);expect(environment.SEMIO_EDIT_HEALTH_WAITED).toBe("1");
}));

test("the closure rule covers every root of the land overlay, so a lane never lacks a directory the tool closure imports",async()=>{
 const {readLandPolicyV1}=await import("../../🚉️land/🟦️.ts"),overlay=readLandPolicyV1().overlay;
 for(const root of [...overlay.roots,...overlay.rustRoots])expect(readSnapshotPolicyV1().roots.concat(readSnapshotPolicyV1().rustRoots)).toContain(root);
});

test("a snapshot carries the generated inputs a build consumes (🤖️generated) and still drops ticket output (🗑️generated)",scratch(async directory=>{
 const root=live(directory);
 write(root,"🧰️framework/a/🤖️generated/digest/🦀️.rs","pub const D:u8=1;");write(root,"🧰️framework/a/🗑️generated/out.txt","out");
 const receipt=await snapshotCaptureV1({root,lane:"gen"},ports(directory,{heavyMembers:["node_modules"]}));
 expect(read(receipt.snapshotRoot,"🧰️framework/a/🤖️generated/digest/🦀️.rs")).toBe("pub const D:u8=1;");
 expect(existsSync(join(receipt.snapshotRoot,"🧰️framework/a/🗑️generated"))).toBe(false);
}));

test("a shared fleet store that does not answer is settled before the lane lease is taken: the capture says why in both languages, holds no lease while it asks and goes on without the journal",scratch(async directory=>{
 const root=live(directory),store=join(directory,"not-mounted"),lines:string[]=[],locked:string[][]=[],base=join(directory,"base");
 write(root,".cache/f/machine.json",JSON.stringify({version:1,originId:"g1-m03",storeRoot:store}));
 const notice=(line:string)=>{lines.push(line);locked.push(existsSync(base)?readdirSync(base).filter(name=>name.endsWith(".lock")):[]);};
 const outcome=await snapshotRunV1({root,cwd:root,operation:["run"],mode:"digest",entry:join(root,"repo.mjs"),arguments:[],environment:{SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv,lane:"h95"},ports(directory,{notice}));
 expect(outcome.kind).toBe("inline");
 const reason=storeGateV1.text(store)!;
 const at=lines.findIndex(line=>line.includes(reason.en));
 expect(at).toBe(0);
 expect(locked[at]).toEqual([]);
 expect(await storeGateV1.settle(store)).toBe("missing");
 const german:string[]=[];
 await snapshotRunV1({root,cwd:root,operation:["run"],mode:"digest",entry:join(root,"repo.mjs"),arguments:[],environment:{SEMIO_LANGUAGE:"de"} as NodeJS.ProcessEnv,lane:"h96"},ports(directory,{notice:(line:string)=>german.push(line)}));
 expect(german[0]).toContain(reason.de);
}));

test("the captured root refuses a live door outside the admitted snapshot roster",scratch(async directory=>{
 const root=live(directory),entry=join(root,"outside","door.mjs");
 write(root,"outside/door.mjs","process.exit(42);");
 const request={root,cwd:root,operation:["typecheck"],mode:"root" as const,entry,arguments:[],environment:{SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv,lane:"h95"};
 await expect(snapshotRunV1(request,ports(directory,{notice:()=>{}}))).rejects.toThrow("same source revision");
 const lane=await snapshotTakeLaneV1(join(directory,"base"),"h95",readSnapshotPolicyV1());
 try{expect(lane.busy).toBe(false);}finally{lane.release();}
}));

test("a fresh root reports unverifiable recorded results and releases its lane",scratch(async directory=>{
 const root=live(directory),entry=join(root,"door.mjs"),notices:string[]=[];
 write(root,"door.mjs","process.exit(0)");
 const environment:NodeJS.ProcessEnv={SEMIO_LANGUAGE:"en",SEMIO_SOURCE_SNAPSHOT_FRESH:"1"};
 const request={root,cwd:root,operation:["typecheck"],mode:"root" as const,entry,arguments:["repo","typecheck","--no-importers","🧰️framework/a/x.ts"],environment,lane:"h95"};
 await expect(snapshotRunV1(request,ports(directory,{notice:(line:string)=>{notices.push(line);if(line.startsWith("Tool code pinned")){environment[sourceObservation.definitions.Worker.const.environment]="1";environment.SEMIO_TOOL_SOURCE_SNAPSHOT=process.execPath;}}}))).rejects.toThrow();
 expect(notices.some(line=>line.includes("Could not verify the command result"))).toBe(true);
 expect(existsSync(join(directory,"base","h95.lock"))).toBe(false);
}));

test("a fresh root refuses to launch without the exact execution manifest",scratch(async directory=>{
 const root=live(directory),entry=join(root,"door.mjs");
 write(root,"door.mjs","process.exit(42);");
 mkdirSync(join(directory,"base","h95.execution.json"),{recursive:true});
 const request={root,cwd:root,operation:["typecheck"],mode:"root" as const,entry,arguments:[],environment:{SEMIO_LANGUAGE:"en",SEMIO_SOURCE_SNAPSHOT_FRESH:"1"} as NodeJS.ProcessEnv,lane:"h95"};
 await expect(snapshotRunV1(request,ports(directory,{notice:()=>{}}))).rejects.toThrow("execution manifest");
 const lane=await snapshotTakeLaneV1(join(directory,"base"),"h95",readSnapshotPolicyV1());
 try{expect(lane.busy).toBe(false);}finally{lane.release();}
}));

test("the snapshot base and the machine state root are excluded from Spotlight on macOS only",scratch(async directory=>{
 const base=await snapshotBaseV1(join(directory,"live"),{SEMIO_LAND_CACHE:join(directory,"cache")}),overlay=dirname(base),marker=".metadata_never_index";
 expect(existsSync(join(overlay,marker))).toBe(process.platform==="darwin");
 expect(await snapshotBaseV1(join(directory,"live"),{SEMIO_LAND_CACHE:join(directory,"cache")})).toBe(base);
 write(directory,"live/.cache/keep","x");
 expect(snapshotMachineStateUnindexedV1(join(directory,"live"))).toBe(process.platform==="darwin");
 expect(existsSync(join(machinePathV1(join(directory,"live"),".cache"),marker))).toBe(process.platform==="darwin");
}));

test("a file that never rests is copied a bounded number of times, kept at its latest complete version and recorded, and the capture does not list the whole tree again",scratch(async directory=>{
 const root=live(directory);let counter=0,copies=0,listed=0;
 const receipt=await snapshotCaptureV1({root,lane:"churn"},ports(directory,{afterCopy:(path:string)=>{if(path==="🧰️framework/a/x.ts"){copies++;write(root,path,`export const x=${100+ ++counter};\n`);}},beforeRound:()=>{listed++;}}));
 expect(copies).toBe(policy.capture.maximumRounds*policy.capture.fileRetries);
 expect(receipt.consistent).toBe(false);
 expect(receipt.moved).toEqual(["🧰️framework/a/x.ts"]);
 expect(read(receipt.snapshotRoot,"🧰️framework/a/x.ts")).toMatch(/^export const x=1\d\d;\n$/u);
 expect(existsSync(join(receipt.snapshotRoot,"🧰️framework/a/y.ts"))).toBe(true);
 expect(readdirSync(join(receipt.snapshotRoot,"🧰️framework/a")).filter(name=>name.includes(".snapshot-"))).toEqual([]);
 expect(validateSnapshotReceiptV1(receipt)).toEqual([]);
}));

test("files born after the first listing are not chased: the cut is the listing and later rounds look only at what was copied",scratch(async directory=>{
 const root=live(directory);let born=false;
 const receipt=await snapshotCaptureV1({root,lane:"cut"},ports(directory,{afterCopy:()=>{if(!born){born=true;write(root,"🧰️framework/a/late.ts","export const late=1;\n");}}}));
 expect(receipt.consistent).toBe(true);
 expect(existsSync(join(receipt.snapshotRoot,"🧰️framework/a/late.ts"))).toBe(false);
 const next=await snapshotCaptureV1({root,lane:"cut"},ports(directory));
 expect(read(next.snapshotRoot,"🧰️framework/a/late.ts")).toBe("export const late=1;\n");
}));

test("the wait texts name their typed reason in both languages",()=>{
 for(const key of ["wait.base-queue","wait.file-churn"] as const){
  expect(texts.messages[key].en).toContain(key.slice("wait.".length));
  expect(texts.messages[key].de).toContain(key.slice("wait.".length));
 }
});

test("light root snapshot preparation holds admission through manifest and returns it before the child queues",scratch(async directory=>{
 for(const [index,row] of preparationCases.cases.entries()){
  const work=join(directory,String(index)),root=live(work),base=join(work,"base"),eventsFile=join(work,"events"),events=()=>readFileSync(eventsFile,"utf8").trim().split("\n");
  const mark=(event:string)=>appendFileSync(eventsFile,event+"\n");
  write(root,"repo.mjs",`import {appendFileSync,existsSync} from "node:fs";
const args=process.argv.slice(2);
if(args[0]!==${JSON.stringify(row.operation)}||process.env.SEMIO_HOST_CAPACITY_GRANT||!existsSync(${JSON.stringify(join(base,"light.lock"))}))process.exit(8);
appendFileSync(process.env.PROBE,"runner-queued\\n");`);
  const cancelled=Error("preparation cancelled"),controller=new AbortController();
  const result=await snapshotRunV1({root,cwd:root,operation:[row.operation],mode:"root",entry:join(root,"repo.mjs"),arguments:[row.operation],environment:{PROBE:eventsFile},lane:"light"},{
   ...ports(work),signal:controller.signal,notice:()=>{},beforeRound:()=>{if(!events().includes("capture"))mark("capture");},
   scopeRequest:request=>{mark("scope");return request;},
   prepareCapacity:async(body,signal)=>{
    mark("queued");
    expect(existsSync(base)).toBe(false);
    if("cancel" in row&&row.cancel==="in-queue"){controller.abort(cancelled);signal?.throwIfAborted();}
    mark("granted");
    const result=await body({SEMIO_HOST_CAPACITY_GRANT:"fixture-preparation"},signal);
    expect(existsSync(join(base,"light.execution.json"))).toBe(true);
    mark("manifest");mark("released");
    if("cancel" in row)controller.abort(cancelled);
    return result;
   },
  }).then(value=>{expect(value).toMatchObject({kind:"spawned",code:0});return value.kind;},error=>{expect(error).toBe(cancelled);return "cancelled";});
  expect(result).toBe(row.outcome);
  expect(events()).toEqual(row.events);
  expect(existsSync(join(base,"light.lock"))).toBe(false);
  const oracle=spawnSync("python3",["-I","-c","import graphlib,json,sys; events=json.loads(sys.argv[1]); order=('queued','granted','scope','capture','manifest','released','runner-queued'); graph=graphlib.TopologicalSorter({event:order[:i] for i,event in enumerate(events)}); print(json.dumps(list(graph.static_order())))",JSON.stringify(events())],{encoding:"utf8"});
  expect(oracle.status).toBe(0);
  expect(JSON.parse(oracle.stdout)).toEqual(row.events);
 }
}));

test("the public light root door supplies preparation admission while the digest and held routes skip it",async()=>{
 const values=[
  {operation:["test-file"],mode:"on",expected:true},
  {operation:["test"],mode:"on",expected:true},
  {operation:["typecheck"],mode:"on",expected:true},
  {operation:["typecheck"],mode:"digest",expected:false},
  {operation:["typecheck"],mode:"on",held:true,expected:false},
 ];
 for(const {operation,mode,held,expected} of values){
  const events:string[]=[];
  const code=await snapshotDoorV1(process.cwd(),["repo",...operation],operation,{SEMIO_SOURCE_SNAPSHOT_MODE:mode,...held?{SEMIO_SOURCE_SNAPSHOT:"held"}:{}},undefined,{
   admit:async()=>{throw Error("light operation took full command admission");},
   prepareCapacity:async(body,signal)=>{events.push("prepare");return await body({},signal);},
   wait:async()=>{events.push("health");return "healthy";},
   capture:async(_request,options)=>{
    expect(options?.prepareCapacity!==undefined).toBe(expected);
    expect(options?.scopeRequest!==undefined).toBe(expected);
    return options?.prepareCapacity?.(async()=>({kind:"inline" as const}),options.signal)??{kind:"inline"};
   },
  });
  expect(code).toBeUndefined();
  expect(events).toEqual(expected?["health","prepare"]:[]);
 }
});

test("remote light operation admission includes the same snapshot preparation floor before placement",async()=>{
 const {remoteBudgetV1,remoteOperationTableV1}=await import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts"),table=remoteOperationTableV1();
 for(const row of preparationCases.remoteBudgets){
  const budget=remoteBudgetV1(table.get(row.operation)!,{seconds:60,memoryMegabytes:row.requested});
  expect(budget.memoryMegabytes).toBe(row.expected);
  const oracle=spawnSync("python3",["-I","-c","import sys; print(max(map(int,sys.argv[1:])))",String(row.requested),String(row.executionFloor),String(preparationCases.preparationMegabytes)],{encoding:"utf8"});
  expect(oracle.status).toBe(0);
  expect(Number(oracle.stdout.trim())).toBe(row.expected);
 }
});


test("an automatic planning refresh captures a new held lane once",scratch(async directory=>{
 const root=live(directory),environment:NodeJS.ProcessEnv={SEMIO_LANGUAGE:"en",SEMIO_SOURCE_SNAPSHOT_FRESH:"1"},options=ports(directory,{notice:()=>{}});
 const run=await snapshotRunV1({root,cwd:root,operation:["run","fixture:build"],mode:"digest",entry:join(root,"repo.mjs"),arguments:[],environment,lane:"refresh"},options);
 if(run.kind!=="inline"||!run.finish||!run.receipt)throw Error("expected held planning snapshot");
 try{
  const before=run.receipt,oldReceipt=environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT;
  write(root,"🧰️framework/a/new.ts","export const added=1;\n");
  const next=await snapshotRefreshV1(environment);
  expect(next).toBeDefined();expect(next!.digest).not.toBe(before.digest);expect(next!.root).not.toBe(before.snapshotRoot);
  expect(existsSync(join(before.snapshotRoot,"🧰️framework/a/new.ts"))).toBe(false);
  expect(read(next!.root,"🧰️framework/a/new.ts")).toBe("export const added=1;\n");
  expect(environment.SEMIO_SOURCE_SNAPSHOT).toBe(next!.digest);expect(environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT).not.toBe(oldReceipt);
  expect(await snapshotRefreshV1(environment)).toBeUndefined();
  const nextLock=next!.root+".lock";expect(existsSync(nextLock)).toBe(true);
  await run.finish();expect(existsSync(nextLock)).toBe(false);expect(existsSync(before.snapshotRoot+".lock")).toBe(false);
 }finally{await run.finish();}
}));


test("cancelled automatic planning refresh keeps the original lane and receipt",scratch(async directory=>{
 const root=live(directory),environment:NodeJS.ProcessEnv={SEMIO_LANGUAGE:"en",SEMIO_SOURCE_SNAPSHOT_FRESH:"1"},options=ports(directory,{notice:()=>{}});
 const run=await snapshotRunV1({root,cwd:root,operation:["run","fixture:build"],mode:"digest",entry:join(root,"repo.mjs"),arguments:[],environment,lane:"cancel-refresh"},options);
 if(run.kind!=="inline"||!run.finish||!run.receipt)throw Error("expected held planning snapshot");
 try{
  const before=environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT,reason=Error("cancelled refresh");
  await expect(snapshotRefreshV1(environment,AbortSignal.abort(reason))).rejects.toBe(reason);
  expect(environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT).toBe(before);
  expect(environment.SEMIO_SOURCE_SNAPSHOT).toBe(run.receipt.digest);
  expect(existsSync(run.receipt.snapshotRoot+".lock")).toBe(true);
 }finally{await run.finish();}
 expect(existsSync(run.receipt.snapshotRoot+".lock")).toBe(false);
}));


test("finishing during a refresh discards the replacement without changing the receipt",scratch(async directory=>{
 const root=live(directory),environment:NodeJS.ProcessEnv={SEMIO_LANGUAGE:"en",SEMIO_SOURCE_SNAPSHOT_FRESH:"1"};
 let pause=false,enter!:()=>void,release!:()=>void;
 const entered=new Promise<void>(resolve=>{enter=resolve;}),gate=new Promise<void>(resolve=>{release=resolve;});
 const options=ports(directory,{notice:()=>{},link:async()=>{if(pause){enter();await gate;}}});
 const run=await snapshotRunV1({root,cwd:root,operation:["run","fixture:build"],mode:"digest",entry:join(root,"repo.mjs"),arguments:[],environment,lane:"race-refresh"},options);
 if(run.kind!=="inline"||!run.finish||!run.receipt)throw Error("expected held planning snapshot");
 const original=environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT;pause=true;
 const pending=snapshotRefreshV1(environment);
 try{
  await entered;await run.finish();release();
  expect(await pending).toBeUndefined();expect(environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT).toBe(original);
  expect(readdirSync(join(directory,"base")).filter(name=>name.endsWith(".lock"))).toEqual([]);
 }finally{release();await run.finish();}
}));

test("root snapshot continuation retains its authenticated candidate group",scratch(async directory=>{
 const root=makeFixtureWorkspaceV1("A",directory),store=join(directory,"store"),probe=join(directory,"candidate.json"),generation=createNxAuthorizerReadSessionV1();
 mkdirSync(store,{recursive:true});
 write(root,"🧰️framework/a/x.ts","export const x=1;\n");
 write(root,"tool/kernel.ts",read(root,fixtureEntryV1));
 write(root,"repo.mjs",`import {writeFileSync} from "node:fs"; import {readPartitionPinV1,partitionGroupDigestV1} from ${JSON.stringify(join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔀️partition/📌️retention/🟦️.ts"))}; const env=process.env,group=env.SEMIO_SEALED_PARTITION_PIN&&env.SEMIO_SEALED_PARTITION_ROOT?readPartitionPinV1(env.SEMIO_SEALED_PARTITION_ROOT,env.SEMIO_SEALED_PARTITION_PIN):undefined; writeFileSync(env.PROBE,JSON.stringify({digest:group?partitionGroupDigestV1(group):null,door:group?.door.digest??null,claimed:env.SEMIO_SEALED_PARTITION_DIGEST??null}));`);
 const candidate=await promoteLiveTreeV1(root,fixtureEntryV1,{SEMIO_LANGUAGE:"en"},()=>{},undefined,{stage:true,generation,isolatedStore:store});
 const kernel=await promoteLiveTreeV1(root,"tool/kernel.ts",{SEMIO_LANGUAGE:"en"},()=>{},undefined,{stage:true,generation,isolatedStore:store});
 expect(candidate.status).toBe("staged");expect(kernel.status).toBe("staged");
 const group=partitionGroupV1(candidate.pointer,[kernel.pointer]),pin=pinPartitionCandidateV1(store,group);expect(pin).toBeDefined();
 try{
  expect(readPartitionPinV1(store,pin!)).toEqual(group);
  const environment=ownedPinEnvironmentV1({SEMIO_LANGUAGE:"en",SEMIO_REPO_SEAL:"sealed",SEMIO_SEALED_PARTITION_PIN:pin!,SEMIO_SEALED_PARTITION_ROOT:store,SEMIO_SEALED_PARTITION_DIGEST:partitionGroupDigestV1(group),SEMIO_SEALED_DOOR_DIGEST:group.door.digest,PROBE:probe});
  expect(pinScopeV1(environment)).toBe("inherit");
  expect(()=>snapshotContinuationPinV1({...environment,SEMIO_SEALED_PARTITION_DIGEST:"0".repeat(64)},{})).toThrow("Authenticated snapshot continuation partition required");
  expect(()=>snapshotContinuationPinV1({...environment,SEMIO_SEALED_DOOR_DIGEST:"0".repeat(64)},{})).toThrow("Authenticated snapshot continuation partition required");
  const held=snapshotContinuationPinV1(environment,{}),heldToken=held.environment.SEMIO_SEALED_PARTITION_PIN!;
  expect(heldToken).not.toBe(pin);expect(readPartitionPinV1(store,heldToken)).toEqual(group);held.release();expect(readPartitionPinV1(store,heldToken)).toBeUndefined();
  expect(snapshotContinuationPinV1({...environment,SEMIO_SEALED_PARTITION_OWNER:undefined},{SAFE:"yes"}).environment).toEqual({SAFE:"yes"});
  const outcome=await snapshotRunV1({root,cwd:root,operation:["test-file"],mode:"root",entry:join(root,"repo.mjs"),arguments:["test-file","fixture.ts"],environment,lane:"candidate"},ports(directory,{notice:()=>{}}));
  expect(outcome.kind).toBe("spawned");if(outcome.kind!=="spawned")return;expect(outcome.code).toBe(0);
  expect(JSON.parse(readFileSync(probe,"utf8"))).toEqual({digest:partitionGroupDigestV1(group),door:group.door.digest,claimed:partitionGroupDigestV1(group)});
 }finally{releasePartitionPinV1(store,pin!);}
}),30000);
