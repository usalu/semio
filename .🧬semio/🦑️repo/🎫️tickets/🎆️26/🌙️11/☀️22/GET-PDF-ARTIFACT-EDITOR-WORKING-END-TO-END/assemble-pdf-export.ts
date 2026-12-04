import { createHash } from "node:crypto";
import { copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { selectPdfAssembly, verifySelectedSources } from "./pdf-export-custody.ts";

/** 📦️ Joins two independently observed PDF builds without changing either custody receipt. */
const generated=resolve(import.meta.dir,"🗑️generated"),oldPath=join(generated,"pdf-custody-uQsOXQ","receipt.json"),freshPath=resolve(process.argv[2] ?? "");
const distance=relative(generated,freshPath);
if (process.argv.length!==3 || !isAbsolute(freshPath) || distance.startsWith(".."+sep) || distance===".." || !/^pdf-export-custody-[^/\\]+[\\/]receipt\.json$/u.test(distance)) throw Error("Expected a completed pdf-export observer receipt in this ticket");
const oldBytes=await readFile(oldPath),freshBytes=await readFile(freshPath),old=JSON.parse(oldBytes.toString()),fresh=JSON.parse(freshBytes.toString()),selected=selectPdfAssembly(old,fresh);
const oldDir=dirname(oldPath),freshDir=dirname(freshPath);
await verifySelectedSources(oldDir,selected.filter(row=>row.from==="old"));
await verifySelectedSources(freshDir,selected.filter(row=>row.from==="fresh"));
await mkdir(generated,{recursive:true}); const output=await mkdtemp(join(generated,"pdf-export-assembly-")); let complete=false;
try {
 for(const row of selected) await copyFile(join(row.from==="old"?oldDir:freshDir,row.name),join(output,row.name));
 await verifySelectedSources(output,selected);
 await verifySelectedSources(oldDir,selected.filter(row=>row.from==="old"));
 await verifySelectedSources(freshDir,selected.filter(row=>row.from==="fresh"));
 if(!(await readFile(oldPath)).equals(oldBytes)||!(await readFile(freshPath)).equals(freshBytes)) throw Error("Source receipts changed during assembly");
 const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
 await writeFile(join(output,"assembly.json"),JSON.stringify({version:1,kind:"independent-observer-join",sources:{old:{receipt:oldPath,sha256:hash(oldBytes),log:old.log,target:old.target},fresh:{receipt:freshPath,sha256:hash(freshBytes),log:fresh.log,target:fresh.target}},files:selected},null,2)+"\n",{flag:"wx"});
 complete=true; process.stdout.write(`PDF export assembly: ${output}\n`);
} finally { if(!complete) await rm(output,{recursive:true,force:true}); }
