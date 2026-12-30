/** 🧪 Demonstrates the existing scan side effect in a scratch-only replica. */
import { afterAll, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { dirname, join, parse } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const ticket=dirname(fileURLToPath(import.meta.url));let root=realpathSync(ticket);
while(!existsSync(join(root,".git"))){const parent=dirname(root);if(parent===root||parent===parse(root).root)throw Error("Repository root unavailable");root=parent;}
const base=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree");
const replica=await import(pathToFileURL(join(base,"🔁️replica/🟦️.ts")).href);
const boundary=await import(pathToFileURL(join(base,"🚧️boundary/🟦️.ts")).href);
const scratch=mkdtempSync(join(ticket,"🗑️generated","held-compare-")),store=join(scratch,"store"),tree=join(scratch,"tree");
mkdirSync(store);mkdirSync(tree);
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));

test("shared enumeration and publish walking have different custody effects",async()=>{
 const held=await replica.openReplicaV1({worktree:tree,storeRoot:store,originId:"held",groupId:"g1",lock:false,pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0});
 try{
  const stale=join(tree,"stale.txt"),sidecar=join(tree,"._custody");
  writeFileSync(stale,"pre-marker bytes\n");writeFileSync(sidecar,"synthetic local metadata\n");
  const past=(Date.now()-60000)/1000;utimesSync(stale,past,past);
  const boot=join(tree,".cache","f","boot");mkdirSync(boot,{recursive:true});
  const marker=join(boot,"rebaseline.json");writeFileSync(marker,JSON.stringify({version:1,sequence:1,by:"heal-g1-server",atMs:Date.now()}));
  const scan=await boundary.scanSharedV1(tree,held.ignore);
  expect(scan.entries.some((entry:{path:string})=>entry.path==="stale.txt")).toBe(true);
  expect(scan.refused).toEqual([]);
  expect(readFileSync(sidecar,"utf8")).toBe("synthetic local metadata\n");
  expect(readFileSync(stale,"utf8")).toBe("pre-marker bytes\n");
  await replica.walkLocalV1(held);
  expect(existsSync(sidecar)).toBe(false);
  expect(readFileSync(stale,"utf8")).toBe("pre-marker bytes\n");
  expect(existsSync(marker)).toBe(true);
  expect(existsSync(join(store,"v1","origins","held","segments"))).toBe(false);
 }finally{await replica.closeReplicaV1(held);}
},30000);
