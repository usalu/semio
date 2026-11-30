import {readFileSync} from "node:fs";
import {brotliDecompressSync} from "node:zlib";
import {heapStats} from "bun:jsc";
import {internJsonStringsV1,graphStringInternerV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🟨️.mjs";
import {createStringSharingV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🪢️string-sharing/🟦️.ts";

const [,, count="300", mode="raw"]=process.argv;
const gen="/Users/ueli/Documents/semio/.cache/b/g/m/generations";
const manifest=JSON.parse(readFileSync(`${gen}/m/a09127b692d0a7b02a627d07329d84db479232b01a05dc7446bc89894da27601.json`,"utf8"));
const names=Object.keys(manifest.owners).sort();
const step=Math.max(1,Math.floor(names.length/Number(count)));
const picked=names.filter((_,at)=>at%step===0).slice(0,Number(count));
const raw:string[]=[];let bytes=0;
for(const name of picked){try{const text=brotliDecompressSync(readFileSync(`${gen}/o/${manifest.owners[name].fragment}.json.br`)).toString("utf8");raw.push(text);bytes+=text.length;}catch{}}
Bun.gc(true);const beforeStats=heapStats(),before=beforeStats.heapSize+beforeStats.extraMemorySize;
const keep:unknown[]=[];const sharing=createStringSharingV1();
for(const text of raw){const value=JSON.parse(text);keep.push(mode==="shared"?sharing.share(value):mode==="live"?internJsonStringsV1(value,graphStringInternerV1):value);}
Bun.gc(true);Bun.gc(true);
const stats=heapStats(),after=stats.heapSize+stats.extraMemorySize;
console.log(JSON.stringify({mode,owners:keep.length,jsonKB:Math.round(bytes/1024),heapMB:+((after-before)/1048576).toFixed(1),perOwnerKB:+((after-before)/1024/keep.length).toFixed(1),objects:stats.objectCount-beforeStats.objectCount,strings:(stats.objectTypeCounts.string??0)-(beforeStats.objectTypeCounts.string??0),arrays:(stats.objectTypeCounts.Array??0)-(beforeStats.objectTypeCounts.Array??0),objectsOnly:(stats.objectTypeCounts.Object??0)-(beforeStats.objectTypeCounts.Object??0),distinctStrings:mode==="shared"?sharing.size:undefined}));
