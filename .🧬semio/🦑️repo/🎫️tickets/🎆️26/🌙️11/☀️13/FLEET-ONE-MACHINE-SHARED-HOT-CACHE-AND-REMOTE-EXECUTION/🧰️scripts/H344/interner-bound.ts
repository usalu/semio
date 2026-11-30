import {readFileSync} from "node:fs";
import {brotliDecompressSync} from "node:zlib";
import {heapStats} from "bun:jsc";
import {createStringInternerV1,internJsonStringsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🟨️.mjs";
const [,, bound="8388608", minLen="24", count="5100"]=process.argv;
const gen="/Users/ueli/Documents/semio/.cache/b/g/m/generations";
const manifest=JSON.parse(readFileSync(`${gen}/m/a09127b692d0a7b02a627d07329d84db479232b01a05dc7446bc89894da27601.json`,"utf8"));
const names=Object.keys(manifest.owners).sort().slice(0,Number(count));
const interner=bound==="none"?undefined:createStringInternerV1({maximumCharacters:Number(bound),minimumLength:Number(minLen)});
const keep:unknown[]=[];let chars=0;
const snap=()=>{Bun.gc(true);Bun.gc(true);const s=heapStats();return s.heapSize+s.extraMemorySize;};
const before=snap();
for(const name of names){try{const value=JSON.parse(brotliDecompressSync(readFileSync(`${gen}/o/${manifest.owners[name].fragment}.json.br`)).toString("utf8"));keep.push(interner?internJsonStringsV1(value,interner):value);}catch{}}
const after=snap();
console.log(JSON.stringify({bound,minLen,owners:keep.length,retainedMB:+((after-before)/1048576).toFixed(0),interner:interner?.stats()}));
