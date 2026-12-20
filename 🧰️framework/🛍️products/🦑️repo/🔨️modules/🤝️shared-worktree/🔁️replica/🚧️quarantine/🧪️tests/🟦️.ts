/** 🚧️ Contract: the quarantine finds the live put of a named origin that republished old content, keeps the stale bytes under `lost/`, puts the replaced content back over the file and writes one audit row; a dry run writes nothing; a file that changed since is left; a put with new content is kept.
 * @see ../../../🎣️tiers/🧬️schema/🔣️.json `StaleContentCase` */
import {lostCopyV1} from "../../🗃️lost-layout/🟦️.ts";
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync,existsSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {appendEventsV1,formatHlcV1,writeBlobV1} from "../../../📒️journal/🟦️.ts";
import {quarantineStalePutsV1,quarantineTextV1,reassertHeadPathsV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-quarantine-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");

async function world(){
 const store=temp("store"),worktree=temp("tree"),source=temp("blobs"),now=Date.now();
 const blob=async(text:string,origin:string):Promise<string>=>{const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,origin,sha(text),file);return sha(text);};
 const hlc=(offset:number,origin:string):string=>formatHlcV1({ms:now+offset,counter:0},origin);
 const put=async(origin:string,path:string,text:string,offset:number,base:string|null):Promise<void>=>{await appendEventsV1(store,origin,[{version:1,hlc:hlc(offset,origin),operation:"put",path,sha256:await blob(text,origin),bytes:text.length,executable:false,base}]);};
 return {store,worktree,now,put,write:(path:string,text:string):void=>{mkdirSync(join(worktree,".cache","f"),{recursive:true});writeFileSync(join(worktree,path),text);}};
}

test("a live put that republished old content is quarantined, audited and the replaced content comes back",async()=>{
 const {store,worktree,now,put,write}=await world();
 await put("good","a.txt","one\n",-4000,null);
 await put("good","a.txt","two\n",-3000,sha("one\n"));
 await put("bad","a.txt","one\n",-2000,sha("two\n"));
 await put("good","b.txt","fresh\n",-4000,null);
 await put("bad","b.txt","newer\n",-1000,sha("fresh\n"));
 write("a.txt","one\n");write("b.txt","newer\n");
 const request={origins:["bad"],sinceMs:now-10_000,dryRun:true} as const;
 const dry=await quarantineStalePutsV1(store,worktree,request);
 expect(dry.rows.map(row=>[row.path,row.outcome])).toEqual([["a.txt","would-restore"]]);
 expect(readFileSync(join(worktree,"a.txt"),"utf8")).toBe("one\n");
 const done=await quarantineStalePutsV1(store,worktree,{...request,dryRun:false});
 expect(done.restored).toBe(1);
 expect(readFileSync(join(worktree,"a.txt"),"utf8")).toBe("two\n");
 expect(readFileSync(join(worktree,"b.txt"),"utf8")).toBe("newer\n");
 const audit=readFileSync(join(worktree,".cache","f","quarantine.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
 expect(audit).toHaveLength(1);
 expect(audit[0]).toMatchObject({path:"a.txt",origin:"bad",stale:sha("one\n"),restored:sha("two\n"),outcome:"restored"});
 expect(readFileSync(lostCopyV1(join(worktree,".cache","f","lost"),audit[0].hlc,"a.txt"),"utf8")).toBe("one\n");
 const again=await quarantineStalePutsV1(store,worktree,{...request,dryRun:false});
 expect(again.restored).toBe(0);
},60_000);

test("a file that changed since the stale put is left alone and the messages exist in both languages",async()=>{
 const {store,worktree,now,put,write}=await world();
 await put("good","a.txt","one\n",-4000,null);
 await put("good","a.txt","two\n",-3000,sha("one\n"));
 await put("bad","a.txt","one\n",-2000,sha("two\n"));
 write("a.txt","edited since\n");
 const report=await quarantineStalePutsV1(store,worktree,{origins:["bad"],sinceMs:now-10_000,dryRun:false});
 expect(report.rows.map(row=>row.outcome)).toEqual(["changed"]);
 expect(readFileSync(join(worktree,"a.txt"),"utf8")).toBe("edited since\n");
 expect(existsSync(join(worktree,".cache","f","quarantine.jsonl"))).toBe(false);
 for(const language of ["en","de"] as const)expect(quarantineTextV1(language,"quarantine.report",{mode:"x",candidates:1,origins:"bad",restored:1,changed:0,missing:0,scanned:3})).toContain("bad");
},60_000);

test("a file edited between the check and the swap is never overwritten (compare-and-swap)",async()=>{
 const {store,worktree,now,put,write}=await world();
 await put("good","a.txt","one\n",-4000,null);
 await put("good","a.txt","two\n",-3000,sha("one\n"));
 await put("bad","a.txt","one\n",-2000,sha("two\n"));
 write("a.txt","one\n");
 const report=await quarantineStalePutsV1(store,worktree,{origins:["bad"],sinceMs:now-10_000,dryRun:false},{beforeSwap:async()=>{writeFileSync(join(worktree,"a.txt"),"newer local edit\n");}});
 expect(report.rows.map(row=>row.outcome)).toEqual(["changed"]);
 expect(report.restored).toBe(0);
 expect(readFileSync(join(worktree,"a.txt"),"utf8")).toBe("newer local edit\n");
 expect(existsSync(join(worktree,".cache","f","quarantine.jsonl"))).toBe(false);
},60_000);

test("a blind put of any older content of the path is caught and a replica that holds the replaced bytes queues a republish",async()=>{
 const {store,worktree,now,put,write}=await world();
 await put("good","package.json","one\n",-9000,null);
 await put("good","package.json","two\n",-8000,sha("one\n"));
 await put("good","package.json","three\n",-7000,sha("two\n"));
 await put("bad","package.json","one\n",-2000,null);
 await put("good","fresh.txt","same\n",-4000,null);
 await put("bad","fresh.txt","brand new\n",-1000,null);
 await put("good","held.txt","a\n",-9000,null);
 await put("good","held.txt","b\n",-8000,sha("a\n"));
 await put("bad","held.txt","a\n",-2000,null);
 write("package.json","one\n");write("fresh.txt","brand new\n");write("held.txt","b\n");
 const request={origins:["bad"],sinceMs:now-10_000,dryRun:true} as const;
 const dry=await quarantineStalePutsV1(store,worktree,request);
 expect(dry.rows.map(row=>[row.path,row.outcome]).sort()).toEqual([["held.txt","would-reassert"],["package.json","would-restore"]]);
 expect(existsSync(join(worktree,".cache","f","reassert-queue.jsonl"))).toBe(false);
 const done=await quarantineStalePutsV1(store,worktree,{...request,dryRun:false});
 expect([done.restored,done.reasserted]).toEqual([1,1]);
 expect(readFileSync(join(worktree,"package.json"),"utf8")).toBe("three\n");
 expect(readFileSync(join(worktree,"held.txt"),"utf8")).toBe("b\n");
 expect(readFileSync(join(worktree,"fresh.txt"),"utf8")).toBe("brand new\n");
 const queue=readFileSync(join(worktree,".cache","f","reassert-queue.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
 expect(queue).toEqual([{version:1,path:"held.txt",sha256:sha("b\n"),base:sha("a\n"),hlc:expect.any(String)}]);
 const audit=readFileSync(join(worktree,".cache","f","quarantine.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line).outcome).sort();
 expect(audit).toEqual(["reasserted","restored"]);
},60_000);

test("the journal head of a path is republished on the stale content the fleet pins, only from a file that holds exactly that head",async()=>{
 const {store,worktree,put,write}=await world();
 await put("m16","patch.txt","good\n",-9000,null);
 await put("m14","patch.txt","half\n",-3000,sha("good\n"));
 await put("m14","patch.txt","fixed\n",-2994,sha("half\n"));
 await put("m14","other.txt","x\n",-2990,null);
 write("patch.txt","fixed\n");write("other.txt","different\n");
 const request={paths:["patch.txt","other.txt","gone.txt"],stale:sha("half\n"),dryRun:true};
 expect((await reassertHeadPathsV1(store,worktree,request)).map(row=>[row.path,row.outcome])).toEqual([["patch.txt","would-reassert"],["other.txt","differs"],["gone.txt","no-put"]]);
 expect(existsSync(join(worktree,".cache","f","reassert-queue.jsonl"))).toBe(false);
 const done=await reassertHeadPathsV1(store,worktree,{...request,dryRun:false});
 expect(done.map(row=>row.outcome)).toEqual(["reasserted","differs","no-put"]);
 const queue=readFileSync(join(worktree,".cache","f","reassert-queue.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
 expect(queue).toEqual([{version:1,path:"patch.txt",sha256:sha("fixed\n"),base:sha("half\n"),hlc:expect.any(String)}]);
 expect(readFileSync(join(worktree,"patch.txt"),"utf8")).toBe("fixed\n");
},60_000);
