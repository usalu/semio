/** 🔄 Rename the owned style mutations with their schema, descriptors and callers. */
import {readdir,rename} from "node:fs/promises";
import {join} from "node:path";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx";
const mutations=join(root,"🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations");
const names=[["InternCellFormat","SetCellFormat"],["internCellFormat","setCellFormat"],["intern-cell-format","set-cell-format"],["intern_cell_format","set_cell_format"],["Intern Cell Format","Set Cell Format"],["InternStyleDependencies","SetStyleDependencies"],["internStyleDependencies","setStyleDependencies"],["intern-style-dependencies","set-style-dependencies"],["intern_style_dependencies","set_style_dependencies"],["Intern Style Dependencies","Set Style Dependencies"]];
let updates:{old:string,path:string,source:string,next:string}[]=[];
async function scan(dir:string){for(const e of await readdir(dir,{withFileTypes:true})){const p=join(dir,e.name);if(e.isDirectory())await scan(p);else if(e.isFile()&&/\.(rs|json|graphql|semio|ts)$/.test(e.name)){const f=Bun.file(p);if(f.size>1000000)continue;const source=await f.text();let next=source;for(const [a,b] of names)next=next.replaceAll(a,b);if(p.endsWith("🎨️intern-cell-format/🦀️.rs")||p.endsWith("🎨️intern-style-dependencies/🦀️.rs")){assert(next.includes('verb: "intern"'));next=next.replace('verb: "intern"','verb: "set"');}if(next!==source){let path=p;for(const [a,b] of names)path=path.replaceAll(a,b);updates.push({old:p,path,source,next});}}}}
await scan(root);console.log(updates.map(x=>x.old).join("\n"));assert.equal(updates.length,17,"unexpected owner/caller set");
for(const pair of [["🎨️intern-cell-format","🎨️set-cell-format"],["🎨️intern-style-dependencies","🎨️set-style-dependencies"]])assert(!(await Bun.file(join(mutations,pair[1],"🦀️.rs")).exists()),"destination exists");
for(const x of updates)assert.equal(await Bun.file(x.old).text(),x.source,"source changed during preparation");
for(const pair of [["🎨️intern-cell-format","🎨️set-cell-format"],["🎨️intern-style-dependencies","🎨️set-style-dependencies"]])await rename(join(mutations,pair[0]),join(mutations,pair[1]));
updates.sort((a,b)=>Number(!a.path.endsWith(".json"))-Number(!b.path.endsWith(".json")));
for(const x of updates)await Bun.write(x.path,x.next);
for(const x of updates){assert.equal(await Bun.file(x.path).text(),x.next,"readback mismatch");console.log(createHash("sha256").update(x.next).digest("hex"),x.path)}
console.log("Renamed",updates.length,"owner files; binary tags preserved.");
