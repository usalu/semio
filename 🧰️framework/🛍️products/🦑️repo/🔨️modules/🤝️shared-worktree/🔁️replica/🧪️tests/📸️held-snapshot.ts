/** 📸️ Contract: the snapshot of the compaction judges the puts of an origin the publish gate holds against the head of the path as the batch left it, so two consecutive edits of one file both count, and a snapshot that kept an older head than the journal retains is mended by the next one (g1-m14 17 Dec 2026: `Cargo.toml` `ae24cd6d` then `0791e272`, the snapshots of 18 and 19 Dec 2026 kept `ae24cd6d` and twelve workers seeded from them wrote it to disk).
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `HeldBatchCase` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {appendEventsV1,formatHlcV1,readHeadV1,readNewestSnapshotV1,writeBlobV1,writeSnapshotV1} from "../../📒️journal/🟦️.ts";
import {foldStoreV1,snapshotV1,storeHeldFoldV1} from "../🧮️operations/🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-snapshot-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),path="🧳️gateway-tools/Cargo.toml",other="🧳️gateway-tools/📋️project.json";

async function world(){
 const store=temp("store"),source=temp("blobs"),now=Date.now();
 const attest=(origin:string,body:Record<string,unknown>):void=>{const directory=join(store,"v1","origins",origin);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"attest.json"),JSON.stringify({originId:origin,...body}));};
 const put=async(origin:string,where:string,text:string,offset:number,base:string|null):Promise<string>=>{
  const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,origin,sha(text),file);
  const hlc=formatHlcV1({ms:now+offset,counter:0},origin);
  await appendEventsV1(store,origin,[{version:1,hlc,operation:"put",path:where,sha256:sha(text),bytes:text.length,executable:false,base}]);
  return hlc;
 };
 attest("held",{});attest("good",{publishCode:99});
 return {store,put};
}

test("the fold of a store releases the consecutive edits of a held origin and ends on the last one",async()=>{
 const {store,put}=await world();
 await put("held",path,"zero\n",-9000,null);
 await put("held",path,"one\n",-8000,sha("zero\n"));
 const last=await put("held",path,"zero\n",-7000,sha("one\n"));
 const folded=await foldStoreV1(store,storeHeldFoldV1(store));
 expect(folded.manifest.get(path)).toMatchObject({hlc:last,sha256:sha("zero\n")});
});

test("a blind put of a held origin stays held and a put on the head after it is released",async()=>{
 const {store,put}=await world();
 await put("good",path,"one\n",-9000,null);
 await put("held",path,"stale\n",-8000,null);
 const last=await put("held",path,"two\n",-7000,sha("one\n"));
 const folded=await foldStoreV1(store,storeHeldFoldV1(store));
 expect(folded.manifest.get(path)).toMatchObject({hlc:last,sha256:sha("two\n")});
});

test("a snapshot that kept an older head than the retained journal is mended by the next snapshot",async()=>{
 const {store,put}=await world();
 await put("held",path,"zero\n",-9000,null);
 const edit=await put("held",path,"one\n",-8000,sha("zero\n"));
 const revert=await put("held",path,"zero\n",-7000,sha("one\n"));
 const head=(await readHeadV1(store,"held"))!;
 const stale=await writeStaleSnapshot(store,edit,sha("one\n"),head);
 expect(stale).toContain(edit);
 await put("good",other,"later\n",-1000,null);
 const made=await snapshotV1(store,"good");
 expect(made?.created).toBe(true);
 const newest=await readNewestSnapshotV1(store);
 expect(newest?.manifest.get(path)).toMatchObject({hlc:revert,sha256:sha("zero\n")});
 expect(newest?.manifest.get(other)).toMatchObject({sha256:sha("later\n")});
});

async function writeStaleSnapshot(store:string,hlc:string,sha256:string,head:{segment:number;bytes:number}):Promise<string>{
 const manifest=new Map([[path,{hlc,operation:"put" as const,sha256,bytes:4,executable:false}]]);
 return writeSnapshotV1(store,"good",hlc,manifest,{held:{segment:head.segment,bytes:head.bytes}});
}
