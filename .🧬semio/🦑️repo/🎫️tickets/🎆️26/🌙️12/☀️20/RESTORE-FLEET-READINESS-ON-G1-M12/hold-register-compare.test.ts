/** 🧪 Exercises the staged TypeScript register comparison against a scratch replica. */
import { afterAll, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, parse } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const ticket=dirname(fileURLToPath(import.meta.url));
let root=realpathSync(ticket);
while(!existsSync(join(root,".git"))){const parent=dirname(root);if(parent===root||parent===parse(root).root)throw Error("Repository root not found");root=parent;}
const base=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree");
const replica=await import(pathToFileURL(join(base,"🔁️replica/🟦️.ts")).href);
const journal=await import(pathToFileURL(join(base,"📒️journal/🟦️.ts")).href);
const scratch=mkdtempSync(join(ticket,"🗑️generated","hold-register-"));
const store=join(scratch,"store"),tree=join(scratch,"tree"),blobs=join(scratch,"blobs");
for(const path of [store,tree,blobs])mkdirSync(path);
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));
const events=()=>{const segments=join(store,"v1","origins","held","segments");return existsSync(segments)?readdirSync(segments).sort().flatMap(name=>readFileSync(join(segments,name),"utf8").split("\n").filter(Boolean)):[];};

test("held register inspection detects mismatch without changing state, marker, bytes, or own journal",async()=>{
 const content="peer baseline\n",sha=createHash("sha256").update(content).digest("hex"),blob=join(blobs,sha);
 writeFileSync(blob,content);
 await journal.writeBlobV1(store,"peer",sha,blob);
 await journal.appendEventsV1(store,"peer",[{version:1,hlc:journal.formatHlcV1({ms:Date.now()-1000,counter:0},"peer"),operation:"put",path:"sample.txt",sha256:sha,bytes:Buffer.byteLength(content),executable:false,base:null}]);
 const held=await replica.openReplicaV1({worktree:tree,storeRoot:store,originId:"held",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()+60000});
 try{
  await replica.followOnceV1(held);
  expect(readFileSync(join(tree,"sample.txt"),"utf8")).toBe(content);
  const boot=join(tree,".cache","f","boot");mkdirSync(boot,{recursive:true});
  const marker=join(boot,"rebaseline.json"),hold=join(tree,".cache","f","publication-hold.json");
  const markerText=JSON.stringify({version:1,sequence:1,by:"heal-g1-server",atMs:Date.now()});
  writeFileSync(marker,markerText);writeFileSync(hold,JSON.stringify({version:1,held:true}));
  expect(held.queue.size).toBe(0);
  expect(await replica.inspectRebaselineRegistersV1(held)).toBe(0);
  const id=held.book.find("sample.txt");expect(id).toBeDefined();held.files.clearId(id);
  const before=events(),queue=held.queue.size;
  expect(await replica.inspectRebaselineRegistersV1(held)).toBe(1);
  expect(held.files.live(id)).toBe(false);expect(held.queue.size).toBe(queue);
  expect(readFileSync(marker,"utf8")).toBe(markerText);
  expect(readFileSync(join(tree,"sample.txt"),"utf8")).toBe(content);expect(events()).toEqual(before);
  const cancel=new AbortController();cancel.abort();
  await expect(replica.inspectRebaselineRegistersV1(held,cancel.signal)).rejects.toThrow();
  await replica.publishOnceV1(held);
  expect(readFileSync(marker,"utf8")).toBe(markerText);expect(events()).toEqual(before);
 }finally{await replica.closeReplicaV1(held);}
},30000);
