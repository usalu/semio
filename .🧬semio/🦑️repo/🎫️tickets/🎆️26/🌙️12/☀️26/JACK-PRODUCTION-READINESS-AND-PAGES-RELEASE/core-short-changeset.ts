import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile,realpath} from "node:fs/promises";
import {join,resolve} from "node:path";
import {landAreaOfV1,landBaseProblemsV1,landPathV1,readLandPolicyV1,type LandChangesetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";

const cuts = {
 short: { id: "core-short", sha256: "6ff8b4c700c2320ab4caee3582c1a5a9faac0873a43208bddaa516e3223c0786" },
 steady: { id: "core-steady", sha256: "68fdf48ef18e3881dd10a3d9fd1bd2b2a8c3c4dbea14376b2eb8c4449305db2d" },
};
const hash=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex");

/** 🧾️ Constructs the pinned post-r candidate in memory; callers must check its live bases and inputs before and after a managed check. */
export async function coreShortChangesetV1(root:string,cut:keyof typeof cuts="short"):Promise<LandChangesetV1>{
 const selected=cuts[cut],folder=join(import.meta.dirname,"🗑️generated",selected.id);
 const physical=async(name:string)=>{assert.match(name,/^[a-z]+\.(?:ts|json)$/);const path=join(folder,name);assert(path.length<=256);const stat=await lstat(path);assert(stat.isFile()&&!stat.isSymbolicLink());assert.equal(await realpath(path),path);return readFile(path)};
 const inventory=await physical("inventory.json");assert.equal(hash(inventory),selected.sha256);const document=JSON.parse(inventory.toString());assert.equal(document.schema,"semio.jack.core-short/v1");assert.equal(document.requires,"r");assert.equal(document.entries.length,6);
 if(cut==="steady")assert.equal(document.supersedes,cuts.short.sha256);
 const policy=readLandPolicyV1(),entries:LandChangesetV1["entries"][number][]=[],bytes=new Map<string,Uint8Array>(),bases:Record<string,string>={};
 for(const row of document.entries){assert.equal(landPathV1(root,root,row.path,policy),row.path);assert(!bytes.has(row.path));assert(row.base===null||/^[a-f0-9]{64}$/.test(row.base));assert.match(row.after,/^[a-f0-9]{64}$/);const content=await physical(row.file);assert.equal(hash(content),row.after);bytes.set(row.path,content);if(row.base!==null)bases[row.path]=row.base;entries.push({path:row.path,op:"write",base:row.base,after:row.after,area:landAreaOfV1(row.path,policy).area})}
 return {stage:{version:1,id:selected.id,lane:"agent",title:"",bases,deletes:[]},entries,bytes};
}
if(import.meta.main){const [cut="short",...extra]=process.argv.slice(2);assert(extra.length===0&&(cut==="short"||cut==="steady"));const root=resolve("."),changeset=await coreShortChangesetV1(root,cut),problems=landBaseProblemsV1(root,changeset);console.log(JSON.stringify({entries:changeset.entries.length,problems},null,2));if(problems.length)process.exitCode=2}
