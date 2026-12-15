/** 🧬️ Contract: a put that republishes a committed ancestor of its path over newer content, blind (no base) or on a base this replica does not hold, is held on apply: the file keeps its newer content, a `held-ancestor` event names the commit the content matches, a `held-ancestor` row lands in `.cache/f/held-stale.jsonl` and the newer content is published again on top. The replays are the three blobs of 2026-12-14 that broke the fleet build (E0599 `decode_pack_from_source`) over the content `HEAD` holds, both read from the git history of this repository; the ancestry source is the git history of this repository (`gitPathAncestryV1`), the live checkout (`SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`) when the test runs in a source snapshot without `.git`; git is only read. A committed ancestor written on the head itself (a deliberate revert) applies.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `AncestryPolicy` `AncestryCase`
 * @see ../../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/replica-committed-ancestry-guard-1214.md */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {gitPathAncestryV1} from "../../🌿️git/🟦️.ts";
import {appendEventsV1,formatHlcV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,type ReplicaEventV1,type ReplicaV1} from "../🟦️.ts";

const REPLAYS=[
 {commit:"01324745f808",path:"🧰️framework/🔨️modules/🚪️io/💾️binary/📸️snapshot/🦀️.rs"},
 {commit:"4061a9d158ad",path:"🧰️framework/🔨️modules/🚪️io/🔤️base64/🦀️.rs"},
 {commit:"c2477fa4da59",path:"🧰️framework/🔨️modules/📡️replication/📡️wire/🕹️interaction/🦀️.rs"},
] as const;

const repository=((): string|null=>{for(let at=import.meta.dir;;at=dirname(at)){if(existsSync(join(at,".git")))return at;if(dirname(at)===at)break;}const live=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;return live!==undefined&&existsSync(join(live,".git"))?live:null;})();
const git=(...args:string[]):Buffer|null=>{
 if(repository===null)return null;
 const run=spawnSync("git",args,{cwd:repository,maxBuffer:1<<26,windowsHide:true});
 return run.status===0?run.stdout:null;
};
const blobs=REPLAYS.map(replay=>({...replay,old:git("cat-file","blob",`${replay.commit}:${replay.path}`),head:git("cat-file","blob",`HEAD:${replay.path}`),blob:git("rev-parse",`${replay.commit}:${replay.path}`)?.toString().trim()??null}));
const historied=blobs.every(replay=>replay.old!==null&&replay.blob!==null)&&git("rev-parse","--verify","HEAD")!==null;

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-ancestor-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
const newer=(replay:(typeof blobs)[number]):Buffer=>replay.head!==null&&!replay.head.equals(replay.old!)?replay.head:Buffer.concat([replay.old!,Buffer.from("\n// newer work the fleet held on 2026-12-14\n")]);

async function world(){
 const store=temp("store"),tree=temp("tree"),source=temp("blobs"),now=Date.now(),events:ReplicaEventV1[]=[];
 const put=async(origin:string,path:string,bytes:Buffer,offset:number,base:string|null):Promise<void>=>{
  const file=join(source,sha(bytes));writeFileSync(file,bytes);await writeBlobV1(store,origin,sha(bytes),file);
  await appendEventsV1(store,origin,[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},origin),operation:"put",path,sha256:sha(bytes),bytes:bytes.length,executable:false,base}]);
 };
 const open=():Promise<ReplicaV1>=>openReplicaV1({worktree:tree,storeRoot:store,originId:"b",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()+60_000,ancestry:gitPathAncestryV1(repository!)},event=>events.push(event));
 return {tree,put,open,events};
}

test.skipIf(!historied)("the three blobs replayed on 2026-12-14 are held over newer content and the newer content is published again",async()=>{
 const {tree,put,open,events}=await world();
 const b=await open();
 try{
  for(const replay of blobs){
   await put("good",replay.path,newer(replay),-9000,null);
   await followOnceV1(b);
   expect(readFileSync(join(tree,replay.path)).equals(newer(replay))).toBe(true);
  }
  for(const [index,replay] of blobs.entries())await put("m13",replay.path,replay.old!,-1000+index,index===1?sha(Buffer.from("a stale tree\n")):null);
  await followOnceV1(b);
  const rows=readFileSync(join(tree,".cache","f","held-stale.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line) as {reason:string;path:string;sha256:string;head:string;blob:string;commit:string});
  for(const replay of blobs){
   expect(readFileSync(join(tree,replay.path)).equals(newer(replay))).toBe(true);
   const held=events.find(event=>event.event==="held-ancestor"&&event.path===replay.path);
   expect(held?.origin).toBe("m13");
   expect(held?.loser).toBe(sha(replay.old!));
   expect(held?.winner).toBe(sha(newer(replay)));
   expect(git("rev-parse",`${held!.reason!}:${replay.path}`)?.toString().trim()).toBe(replay.blob!);
   const row=rows.find(item=>item.reason==="held-ancestor"&&item.path===replay.path);
   expect(row?.sha256).toBe(sha(replay.old!));expect(row?.head).toBe(sha(newer(replay)));expect(row?.blob).toBe(replay.blob!);
  }
  await publishOnceV1(b);await followOnceV1(b);
  for(const replay of blobs){
   const head=b.manifest.get(replay.path);
   expect(head?.sha256).toBe(sha(newer(replay)));
   expect(head?.hlc.endsWith("-b")).toBe(true);
   expect(readFileSync(join(tree,replay.path)).equals(newer(replay))).toBe(true);
  }
 }finally{await closeReplicaV1(b);}
},180_000);

test.skipIf(!historied)("a committed ancestor written on the head itself is a deliberate revert and applies",async()=>{
 const {tree,put,open,events}=await world();
 const b=await open(),[replay]=blobs;
 try{
  await put("good",replay!.path,newer(replay!),-9000,null);await followOnceV1(b);
  await put("good",replay!.path,replay!.old!,-1000,sha(newer(replay!)));await followOnceV1(b);
  expect(readFileSync(join(tree,replay!.path)).equals(replay!.old!)).toBe(true);
  expect(events.some(event=>event.event==="held-ancestor")).toBe(false);
 }finally{await closeReplicaV1(b);}
},120_000);
