/** 🗂️ Exercises the first split package through the physical Pages journal. */
import assert from "node:assert/strict";
import {cp,mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {preparePagesJournal,resumePagesJournal} from "./ifc-pages-stage-journal.ts";

const generated=resolve(import.meta.dirname,"🗑️generated");
const prior=join(generated,"r406-auth"),candidate=join(generated,"r409-auth");
const priorPin="d79d91828cb84a23941b1dcec6b213ce9c10ce0a5460f90ef92aea16414b4611";
const nextPin="99d85cb515e27ac8841f8785a565e084bde4d3352f22c18849eadd7b578f2194";
const original=await readPinnedStandaloneIfcSite(prior,priorPin);
const split=await readPinnedStandaloneIfcSite(candidate,nextPin);
assert.ok(split.size>original.size);
const scratch=await mkdtemp(join(generated,"r409-stage-"));
try {
 const checkout=join(scratch,"site"),journal=join(scratch,"journal");
 await cp(prior,checkout,{recursive:true});
 await mkdir(join(checkout,".git"));
 await writeFile(join(checkout,"README.md"),"user-owned");
 const authority=await preparePagesJournal({checkout,journal,candidate,priorPin,nextPin});
 const stop=new Error("interrupted split installation");
 await assert.rejects(resumePagesJournal(authority,nextPin,({phase,path})=>{
  if(phase==="asset"&&path.startsWith("ifc-chunk-"))throw stop;
 }),failure=>failure===stop);
 const staged=await resumePagesJournal(authority,nextPin);
 assert.equal(staged.assets,split.size);
 assert.deepEqual(await readPinnedStandaloneIfcSite(checkout,nextPin),split);
 assert.equal((await resumePagesJournal(authority,nextPin)).changed,0);
 assert.equal(await Bun.file(join(checkout,"README.md")).text(),"user-owned");
 console.log(JSON.stringify({prior:original.size,staged:staged.assets,resumed:true,identical:true}));
}finally{
 await rm(scratch,{recursive:true,force:true});
}
