/** 🕰️ Computes the exact R387 registry for either side of its checked source journal. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {plugin} from "bun";
import {inspectIfcSourceJournal} from "./ifc-source-stage-journal.ts";

const directory=import.meta.dirname,runner=resolve(directory,"ifc-r387-browser-sweep.ts");
const journal=resolve(directory,"🗑️generated/r387-publish/source");
const pin="8c217535cee686f1d69026b40c8dd358792532b6f6b4155b933f356fe790ec80";
const [side,receipt]=Bun.argv.slice(2);
assert.ok(side==="--before"||side==="--after");
assert.match(receipt??"",/^[0-9a-f]{64}$/u);
const rows=await inspectIfcSourceJournal({root:resolve("."),journal,pin,receipt:receipt!});
assert.equal(rows.length,8);
const overlays=rows.map(row=>[row.target,(side==="--before"?row.prior:row.next)?.toString("base64")??null]);
let body=await Bun.file(runner).text();
const replace=(before:string,after:string)=>{
 assert.equal(body.split(before).length,2,before);
 body=body.replace(before,()=>after);
};
replace('import {existsSync} from "node:fs";','import {existsSync as diskExists} from "node:fs";');
replace('import {readFile} from "node:fs/promises";','import {readFile as diskRead} from "node:fs/promises";');
replace("const work=resolve",`const overlays=new Map(${JSON.stringify(overlays)});
const existsSync=path=>overlays.has(path)?overlays.get(path)!==null:diskExists(path);
const readFile=async path=>{
 if(!overlays.has(path))return diskRead(path);
 const data=overlays.get(path);
 if(data===null)throw Object.assign(new Error("Absent journal input "+path),{code:"ENOENT"});
 return Buffer.from(data,"base64");
};
const work=resolve`);
plugin({name:"authenticated-r387-registry-views",setup(builder){
 builder.onLoad({filter:/ifc-r387-browser-sweep[.]ts$/u},({path})=>
  path===runner?{contents:body,loader:"ts",resolveDir:directory}:undefined);
}});
const {r387Fingerprint}=await import(runner);
console.log(JSON.stringify({registry:await r387Fingerprint(),side}));
