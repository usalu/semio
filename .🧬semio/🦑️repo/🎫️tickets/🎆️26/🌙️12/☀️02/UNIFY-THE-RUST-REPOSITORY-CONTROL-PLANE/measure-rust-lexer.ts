import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {createHash} from "node:crypto";
const dir="🧰️framework/🔨️modules/📚️compiler/📖️syntax/🦀️rust",domain="🧰️framework/🛍️products/🦑️repo/🔨️modules";
const {rustTokens}=await import(pathToFileURL(resolve(dir,"🟦️.ts")).href);
const source=[domain+"/📝️todos/🦀️.rs",domain+"/📚️library/🏗️build/🔬️typecheck/📋️plan/🦀️.rs",dir+"/🧬️tokens/🦀️.rs"].map(p=>readFileSync(p,"utf8")).join("\n");
const samples:number[]=[];let total=0;let signature="";
for(let round=0;round<12;round++){
 const start=performance.now();
 const tokens=rustTokens(source+"\n// "+round);
 if(round>1)samples.push(performance.now()-start);
 total=tokens.length;signature=createHash("sha256").update(JSON.stringify(tokens)).digest("hex");
}
samples.sort((a,b)=>a-b);
console.log(JSON.stringify({bytes:Buffer.byteLength(source),total,signature,median:(samples[4]!+samples[5]!)/2,samples}));
