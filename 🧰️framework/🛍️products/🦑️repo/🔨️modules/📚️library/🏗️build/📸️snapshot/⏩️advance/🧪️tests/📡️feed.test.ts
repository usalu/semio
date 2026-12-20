import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {snapshotAcquireV1,snapshotBasePathsV1,type SnapshotAdvancePortsV1} from "../🟦️.ts";
import {snapshotEffectiveLimitsV1,snapshotLimitsWithRootsV1} from "../../🟦️.ts";
import type {SnapshotFeedAnswerV1} from "../../📡️feed/🟦️.ts";
import roster from "./feed-roster.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};

const scratch=(run:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-feed-adv-")),store=join(directory,"store");try{mkdirSync(store,{recursive:true});await storeGateV1.settle(store);await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const read=(directory:string,file:string)=>readFileSync(join(directory,file),"utf8");
const live=(directory:string)=>{
 const root=join(directory,"live");
 write(root,"🧰️framework/a/x.ts","export const x=1;\n");write(root,"🧰️framework/a/y.ts","export const y=2;\n");write(root,"🧰️framework/target/junk.rs","junk");
 write(root,"✏️s/Cargo.toml","[workspace]\n");write(root,"package.json","{}");
 return root;
};
const answers=(rows:readonly (SnapshotFeedAnswerV1|undefined)[]):{ask:SnapshotAdvancePortsV1["feed"];asked:string[]}=>{
 const asked:string[]=[];let at=0;
 return {asked,ask:async(_root,token)=>{asked.push(token);return rows[Math.min(at++,rows.length-1)];}};
};
const options=(directory:string,feed:SnapshotAdvancePortsV1["feed"],extra:Partial<SnapshotAdvancePortsV1>={}):SnapshotAdvancePortsV1&{store:string;base:string}=>({base:join(directory,"base"),store:join(directory,"store"),heavyMembers:["🔌️plugins"],link:async()=>{},sleep:async()=>{},feed,...extra}) as never;
const acquire=(root:string,lane:string,ports:SnapshotAdvancePortsV1&{base:string})=>snapshotAcquireV1({root,lane,mode:"root",base:ports.base,build:true},ports);
const fresh=(root:string,lane:string,ports:SnapshotAdvancePortsV1&{base:string})=>snapshotAcquireV1({root,lane,mode:"root",base:ports.base,build:true},{...ports,fresh:true});
const state=(ports:{base:string})=>JSON.parse(readFileSync(snapshotBasePathsV1(ports.base).state,"utf8")) as {feed?:string;verifiedAtMs:number;generation:number};

test("with a change feed the advance names changes from the feed alone: no scan of the closure, the token travels from one advance to the next",scratch(async directory=>{
 const root=live(directory),feed=answers([{token:"t1"},{token:"t2",paths:["🧰️framework/a/x.ts"]},{token:"t3",paths:[]},{token:"t4",paths:["🧰️framework/a/x.ts"]}]),ports=options(directory,feed.ask);
 const first=(await acquire(root,"lane",ports))!;
 expect([first.via,first.witness,state(ports).feed]).toEqual(["listing","scan","t1"]);
 write(root,"🧰️framework/a/x.ts","export const x=99;\n");
 const second=(await acquire(root,"lane",ports))!;
 expect([second.via,second.witness,second.witnessed,second.missed,second.copied,state(ports).feed]).toEqual(["journal","feed",true,1,1,"t2"]);
 expect(read(second.snapshotRoot,"🧰️framework/a/x.ts")).toBe("export const x=99;\n");
 write(root,"🧰️framework/a/y.ts","export const y=222;\n");
 const unseen=(await acquire(root,"lane",ports))!;
 expect([unseen.witness,unseen.digest,read(unseen.snapshotRoot,"🧰️framework/a/y.ts")]).toEqual(["feed",second.digest,"export const y=2;\n"]);
 const named=(await acquire(root,"lane",ports))!;
 expect(named.digest).toBe(unseen.digest);
 expect(feed.asked).toEqual(["","t1","t2","t3"]);
 const full=(await fresh(root,"lane",options(directory,undefined,{base:ports.base})))!;
 expect(read(full.snapshotRoot,"🧰️framework/a/y.ts")).toBe("export const y=222;\n");
}));

test("a feed that names the changes gives the digest a full verification gives (the file edited, created, deleted, renamed and a folder moved in)",scratch(async directory=>{
 const root=live(directory),feed=answers([{token:"t1"},{token:"t2",paths:["🧰️framework/a/","🧰️framework/a/x.ts","🧰️framework/a/y.ts","🧰️framework/a/z.ts","🧰️framework/a/w.ts","🧰️framework/moved/"]}]),ports=options(directory,feed.ask);
 await acquire(root,"lane",ports);
 appendFileSync(join(root,"🧰️framework/a/x.ts"),"export const more=1;\n");
 rmSync(join(root,"🧰️framework/a/y.ts"));
 write(root,"🧰️framework/a/z.ts","new\n");
 renameSync(join(root,"🧰️framework/a/z.ts"),join(root,"🧰️framework/a/w.ts"));
 write(directory,"outside/moved/m.ts","m\n");write(directory,"outside/moved/s/n.ts","n\n");
 renameSync(join(directory,"outside/moved"),join(root,"🧰️framework/moved"));
 const warm=(await acquire(root,"lane",ports))!;
 expect(warm.witness).toBe("feed");
 const full=(await fresh(root,"verify",options(directory,undefined,{base:join(directory,"verify-base")})))!;
 expect(warm.digest).toBe(full.digest);expect(warm.files).toBe(full.files);
 expect(read(warm.snapshotRoot,"🧰️framework/moved/s/n.ts")).toBe("n\n");
}));

test("a feed that cannot vouch (everything may have changed, or no answer) makes the advance scan the closure as before, and the token is kept only when there is one",scratch(async directory=>{
 const root=live(directory),feed=answers([{token:"t1"},{token:"t2"},undefined,{token:"t4",paths:[]}]),ports=options(directory,feed.ask);
 await acquire(root,"lane",ports);
 write(root,"🧰️framework/a/y.ts","export const y=222;\n");
 const trivial=(await acquire(root,"lane",ports))!;
 expect([trivial.witness,trivial.missed,state(ports).feed,read(trivial.snapshotRoot,"🧰️framework/a/y.ts")]).toEqual(["scan",1,"t2","export const y=222;\n"]);
 write(root,"🧰️framework/a/x.ts","export const x=5;\n");
 const absent=(await acquire(root,"lane",ports))!;
 expect([absent.witness,absent.missed,state(ports).feed,read(absent.snapshotRoot,"🧰️framework/a/x.ts")]).toEqual(["scan",1,undefined,"export const x=5;\n"]);
 write(root,"🧰️framework/a/x.ts","export const x=6;\n");
 const after=(await acquire(root,"lane",ports))!;
 expect([after.witness,read(after.snapshotRoot,"🧰️framework/a/x.ts")]).toEqual(["scan","export const x=6;\n"]);
}));

test("a valid feed replaces the periodic full verification, and without one the declared interval still forces it",scratch(async directory=>{
 const root=live(directory),start=Date.now(),interval=policy.incremental.fullVerifySeconds*1000,feed=answers([{token:"t1"},{token:"t2",paths:[]},{token:"t3",paths:[]}]),ports=options(directory,feed.ask);
 await acquire(root,"lane",{...ports,now:()=>start});
 const late=(await acquire(root,"lane",{...ports,now:()=>start+interval+5000}))!;
 expect([late.via,late.witness]).toEqual(["journal","feed"]);
 expect(state(ports).verifiedAtMs).toBe(start+interval+5000);
 const blind=options(directory,answers([undefined]).ask,{base:ports.base,store:ports.store});
 const forced=(await acquire(root,"lane",{...blind,now:()=>start+2*interval+9000}))!;
 expect([forced.via,forced.witness]).toEqual(["listing","scan"]);
}));

test("roots the persistent snapshot already knows are the effective roots: no listing reads the manifests of the checkout again",()=>{
 const known=snapshotLimitsWithRootsV1(policy as never,["✏️extra"]);
 expect(known.roots).toEqual([...policy.roots,"✏️extra"]);
 expect(snapshotEffectiveLimitsV1("/nonexistent/semio-checkout",known)).toBe(known);
 expect(snapshotEffectiveLimitsV1(mkdtempSync(join(tmpdir(),"semio-roots-")),policy as never).roots).toEqual(policy.roots);
});

test("feed roster changes add and remove Cargo and dependency owner roots",scratch(async directory=>{
 const root=live(directory);
 let paths:readonly string[]=[],token=0;
 const ports=options(directory,async()=>({token:String(++token),paths}));
 for(const row of roster){
  write(root,row.manifest,row.before);
  write(root,row.owner,row.ownerContents);
  write(root,row.file,row.fileContents);
 }
 const initial=(await acquire(root,"lane",ports))!;
 const oracle=(path:string)=>{
  const result=spawnSync("python3",["-I",join(import.meta.dir,"../../📡️feed/🧪️tests/🐍️tree.py"),path],{encoding:"utf8"});
  expect(result.status,result.stderr).toBe(0);
  return JSON.parse(result.stdout);
 };
 const initialTree=oracle(initial.snapshotRoot);
 for(const [index,row] of roster.entries()){
  write(root,row.manifest,row.after);
  paths=[row.manifest];
  const expanded=(await acquire(root,"lane",{...ports,extraPaths:row.explicitPath?paths:[]}))!;
  expect(read(expanded.snapshotRoot,row.file)).toBe(row.fileContents);
  const full=(await fresh(root,"verify",options(directory,undefined,{base:join(directory,"verify-"+index)})))!;
  expect([expanded.via,expanded.digest,expanded.files]).toEqual(["listing",full.digest,full.files]);
  expect(oracle(expanded.snapshotRoot)).toEqual(oracle(full.snapshotRoot));
  paths=[];
  const unchanged=(await acquire(root,"lane",ports))!;
  expect([unchanged.via,unchanged.witness,unchanged.digest]).toEqual(["journal","feed",expanded.digest]);
  write(root,row.manifest,row.before);
  paths=[row.manifest];
  const reduced=(await acquire(root,"lane",ports))!;
  expect([reduced.via,reduced.digest,reduced.files]).toEqual(["listing",initial.digest,initial.files]);
  expect(existsSync(join(reduced.snapshotRoot,row.file))).toBe(false);
  expect(oracle(reduced.snapshotRoot)).toEqual(initialTree);
 }
}));
