/** 🕰️ Checks the original qualification registry using exact retained source preimages. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {plugin} from "bun";
import {inspectIfcSourceJournal} from "./ifc-source-stage-journal.ts";

const directory=import.meta.dirname,runner=resolve(directory,"ifc-integrated-browser-sweep.ts");
const source=resolve(directory,"🗑️generated/r379-publish/source");
const pin="8631985ebc175d550f3ea342ca2aa49370d703499e124626d8340f1168b30623";
const receipt="ecd3cbb827c98a58fa705f1fb207497c00f011bc21eed22c4dc60b768d9be76d";
const rows=await inspectIfcSourceJournal({root:resolve("."),journal:source,pin,receipt});
assert.equal(rows.length,10);
assert.ok(rows.every(row=>row.live===row.entry.after&&!row.pending));
const predecessors=rows.map(row=>[row.target,row.prior?.toString("base64")??null]);
let body=await Bun.file(runner).text();
const replace=(before:string,after:string)=>{
 assert.equal(body.split(before).length,2,before);
 body=body.replace(before,()=>after);
};
replace('import {existsSync} from "node:fs";','import {existsSync as actualExists} from "node:fs";');
replace('import {readFile} from "node:fs/promises";','import {readFile as actualRead} from "node:fs/promises";');
replace("const workspace=resolve(\".\");",`const workspace=resolve(".");
const predecessors=new Map(${JSON.stringify(predecessors)});
const existsSync=path=>predecessors.has(path)?predecessors.get(path)!==null:actualExists(path);
const readFile=async path=>{
 if(!predecessors.has(path))return actualRead(path);
 const data=predecessors.get(path);
 if(data===null)throw Object.assign(new Error("Missing historical input "+path),{code:"ENOENT"});
 return Buffer.from(data,"base64");
};`);
plugin({name:"authenticated-r379-preimages",setup(builder){
 builder.onLoad({filter:/ifc-integrated-browser-sweep[.]ts$/u},({path})=>
  path===runner?{contents:body,loader:"ts",resolveDir:directory}:undefined);
}});
Bun.argv.splice(2,0,"--registry");
await import(runner);
