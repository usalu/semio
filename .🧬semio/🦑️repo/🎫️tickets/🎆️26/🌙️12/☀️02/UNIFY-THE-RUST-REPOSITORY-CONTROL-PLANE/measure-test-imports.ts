import {readdirSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {createHash} from "node:crypto";

const domain="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file";
const {testFileImportedRunnerV1}=await import(resolve(domain,"🧭️runner/🟦️.ts"));
const policy=JSON.parse(readFileSync(join(domain,"🔣️.json"),"utf8"));
const home="🧰️framework/🔨️modules/🏃️process";
const files=readdirSync(home,{recursive:true}).map(String).filter(name=>name.endsWith(".ts")).sort().slice(0,800);
const hash=createHash("sha256");
const texts=files.map(name=>{const text=readFileSync(join(home,name),"utf8");hash.update(JSON.stringify([name,text]));return text;});
const samples=[];
let verdict="";
for(let i=0;i<5;i++){
 const start=performance.now();
 const found=texts.map(source=>testFileImportedRunnerV1(source,policy));
 samples.push(Math.round((performance.now()-start)*10)/10);
 verdict=createHash("sha256").update(JSON.stringify(found)).digest("hex");
}
console.log(JSON.stringify({files:files.length,bytes:texts.reduce((sum,text)=>sum+Buffer.byteLength(text),0),source:hash.digest("hex"),verdict,samples}));
