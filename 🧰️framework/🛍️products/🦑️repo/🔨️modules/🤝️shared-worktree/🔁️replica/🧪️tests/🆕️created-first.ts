/** 🆕️ Contract: an apply round writes the paths the replica never applied before the edits of known paths, so a file that imports a new file is never on disk without it (the `mesh.mjs` case of 2026-12-15, vectors `waves` of `⚙️engine/🧪️tests/🧫️fixtures/🏷️apply-class.json`).
 * @see ../🟦️.ts `createdBeforeEditsV1` */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,seedV1,type ReplicaEventV1,type ReplicaOptionsV1} from "../🟦️.ts";

setDefaultTimeout(120_000);
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`guard-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const put=(root:string,path:string,text:string,ageSeconds=0):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);const at=(Date.now()-ageSeconds*1000)/1000;utimesSync(file,at,at);};
const fast={pollMilliseconds:10,scanSeconds:3600,walkSeconds:3600,sweepMilliseconds:3_600_000,watch:false,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100};
const options=(name:string,store:string):ReplicaOptionsV1=>{const code=temp(`${name}-code`);put(code,"x/🟦️.ts","export const a=1;\n");return {worktree:temp(name),storeRoot:store,originId:`g1-${name}`,groupId:"g1",codeRoot:code,git:{present:true,head:"refs/heads/main",commit:"a".repeat(40),indexTree:"c".repeat(40)},...fast} as ReplicaOptionsV1;};

const published=async(replica:Awaited<ReturnType<typeof openReplicaV1>>,path:string):Promise<void>=>{for(let round=0;round<200;round++){if((await publishOnceV1(replica,undefined,[path])).published>0)return;await Bun.sleep(10);}throw new Error(`${path} was never published`);};

test("the new file lands before the edit of the file that imports it although the edit was published first",async()=>{
 const store=temp("store"),sender=options("sender",store),receiver={...options("receiver",store),concurrency:1} as ReplicaOptionsV1;
 put(sender.worktree,"app/main.txt","export const a=1;\n");
 await seedV1(sender);
 const first=await openReplicaV1(sender),second=await openReplicaV1(receiver);
 try{
  await followOnceV1(second);
  expect(readFileSync(join(receiver.worktree,"app/main.txt"),"utf8")).toBe("export const a=1;\n");
  put(sender.worktree,"app/main.txt","import \"./dep/x.txt\";\n");
  await published(first,"app/main.txt");
  put(sender.worktree,"app/dep/x.txt","export const x=1;\n");
  await published(first,"app/dep/x.txt");
  const seen:string[]=[],hot=second.hot as unknown as {noteMany:(paths:readonly string[],...rest:unknown[])=>unknown},original=hot.noteMany.bind(second.hot);
  hot.noteMany=(paths,...rest)=>{seen.push(...paths);return original(paths,...rest);};
  await followOnceV1(second);await followOnceV1(second);
  expect(seen).toEqual(["app/dep/x.txt","app/main.txt"]);
  expect(readFileSync(join(receiver.worktree,"app/main.txt"),"utf8")).toBe("import \"./dep/x.txt\";\n");
 }finally{await closeReplicaV1(first);await closeReplicaV1(second);}
});
