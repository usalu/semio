import {createHash} from "node:crypto";
import {readFileSync,writeFileSync,mkdirSync,existsSync} from "node:fs";
const d=import.meta.dir+"/🗑️generated/", idx=readFileSync(d+"bim-canonical-1121.json");
const hash=(x:string|Buffer)=>createHash("sha256").update(x).digest("hex");
if(hash(idx)!=="bfba6db35037c5c7b36721f18bdeedbf21e4a9e8f51116e6459a3bf5428877c8")throw Error("index");
const index=JSON.parse(idx.toString()), files=new Map<string,any>();
for(const [dir,pin] of index.deltas){const raw=readFileSync(d+dir+"/updates.json");if(hash(raw)!==pin)throw Error("stage "+dir);for(const row of JSON.parse(raw.toString()))files.set(row[0],{dir,row});}
const found=[...files.entries()].filter(([p])=>p.endsWith("🏗️ifc/🦴️original-structural-analysis/🦀️.rs"));if(found.length!==1)throw Error("upper scope");
const [path,{dir,row}]=found[0], before=readFileSync(d+dir+"/objects/"+row[3]);if(hash(before)!==row[3])throw Error("source");
let text=before.toString();for(const n of ["ifc-wall-authored-phase-source.rs","ifc-wall-no-hosted-openings.rs"])text+="\n"+readFileSync(d+n,"utf8");
const out=d+"house-paid-wall-phase-and-opening-census-source-delta";if(existsSync(out))throw Error("target exists");mkdirSync(out+"/objects",{recursive:true});
const after=hash(text);writeFileSync(out+"/objects/"+after,text);const manifest=JSON.stringify([[path,row[1],row[3],after]])+"\n";writeFileSync(out+"/updates.json",manifest);console.log(JSON.stringify({digest:hash(manifest),preimage:row[3],after}));
