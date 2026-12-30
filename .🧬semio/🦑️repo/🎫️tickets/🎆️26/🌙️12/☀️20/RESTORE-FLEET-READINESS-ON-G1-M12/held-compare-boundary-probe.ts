/** 🧪 Runs real boundary enumeration and sweeping on synthetic ticket scratch only. */
import { strict as assert } from "node:assert";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { dirname, join, parse } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
const ticket=dirname(fileURLToPath(import.meta.url));let root=realpathSync(ticket);
while(!existsSync(join(root,".git"))){const parent=dirname(root);if(parent===root||parent===parse(root).root)throw Error("Repository root unavailable");root=parent;}
const boundary=await import(pathToFileURL(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts")).href);
const tree=mkdtempSync(join(ticket,"🗑️generated","held-boundary-"));
try{
 const stale=join(tree,"stale.txt"),sidecar=join(tree,"._custody");
 writeFileSync(stale,"pre-marker bytes\n");writeFileSync(sidecar,"synthetic local metadata\n");
 const past=(Date.now()-60000)/1000;utimesSync(stale,past,past);
 const boot=join(tree,".cache","f","boot");mkdirSync(boot,{recursive:true});
 const marker=join(boot,"rebaseline.json");writeFileSync(marker,JSON.stringify({version:1,sequence:1,by:"heal-g1-server",atMs:Date.now()}));
 const scan=await boundary.scanSharedV1(tree,boundary.compileIgnoreV1(""));
 assert(scan.entries.some((entry:{path:string})=>entry.path==="stale.txt"));
 assert.equal(scan.refused.length,0);assert.equal(readFileSync(stale,"utf8"),"pre-marker bytes\n");
 assert.equal(readFileSync(sidecar,"utf8"),"synthetic local metadata\n");
 const removed=await boundary.sweepLitterV1(tree);
 assert(removed.includes("._custody"));assert.equal(existsSync(sidecar),false);
 assert.equal(readFileSync(stale,"utf8"),"pre-marker bytes\n");assert(existsSync(marker));
 console.log("production boundary probe: enumeration retained scratch bytes; sweep removed synthetic sentinel");
}finally{rmSync(tree,{recursive:true,force:true});}
