import { test } from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtemp, mkdir, writeFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { plan } from "./static-acceptance-plan.mjs";
import { readJobEvidence, validateJobEvidence } from "./acceptance-evidence.mjs";
const files=[Buffer.from("fixture"),Buffer.from("saved"),Buffer.from("reopened")];
const proof=(stage,names,data)=>({stage,names,readers:["pypdf","pymupdf"],heldHex:"68656c643a206578616374206279746573",attachmentReference:true,bytes:data.length,sha256:createHash("sha256").update(data).digest("hex")});
const rows=locale=>[{step:locale+": referenced attachment removal",pass:true,evidence:{phase:"complete",error:"",notice:locale==="en"?"This attachment is used by an annotation, bookmark, or document action.":"Dieser Anhang wird von einer Anmerkung, einem Lesezeichen oder einer Dokumentaktion verwendet.",source:proof("source",["held.txt","sibling.txt"],files[0]),saved:proof("removed",["held.txt"],files[1]),reopened:proof("removed",["held.txt"],files[2])}},{step:locale+" attachment reference: no console errors beyond known noise",pass:true,evidence:{faults:[],intended:[]}}];
test("sealed locale plan and strict artifact-bound evidence",async()=>{
 const args=["--site","candidate","--run","ref","--gates","attachment-reference"];assert.throws(()=>plan(args));const jobs=plan([...args,"--site-seal","seal.json"]).jobs;assert.deepEqual(jobs.map(x=>x.name),["attachment-reference-en","attachment-reference-de"]);
 const root=await mkdtemp(join(fileURLToPath(new URL("./🗑️generated/",import.meta.url)),"reference-gate-"));try{for(const job of jobs){const locale=job.args[0],v=rows(locale);assert.equal(validateJobEvidence(job,v).pass,true);for(const mutate of [x=>x[0].evidence.notice="wrong",x=>x[0].evidence.saved.names.push("sibling.txt"),x=>x[0].evidence.source.names=["held.txt","held.txt"],x=>x[0].evidence.reopened.heldHex="00",x=>x[0].evidence.saved.attachmentReference=false,x=>x[0].evidence.reopened.readers=["pypdf"],x=>x[1].evidence.faults.push("bad")]){const bad=structuredClone(v);mutate(bad);assert.equal(validateJobEvidence(job,bad).pass,false)}
 const d=join(root,job.name),src=join(d,"attachment-reference-"+locale);await mkdir(src,{recursive:true});await writeFile(join(d,"journey.json"),JSON.stringify(v));assert.equal((await readJobEvidence(root,job)).pass,false);await writeFile(join(src,"source.pdf"),files[0]);await writeFile(join(d,locale+"-attachment-reference.pdf"),files[1]);await writeFile(join(d,locale+"-attachment-reference-reopened.pdf"),files[2]);assert.equal((await readJobEvidence(root,job)).pass,true);await writeFile(join(d,locale+"-attachment-reference-reopened.pdf"),"tamper");assert.equal((await readJobEvidence(root,job)).pass,false);
 }}finally{await rm(root,{recursive:true,force:true})}
});
