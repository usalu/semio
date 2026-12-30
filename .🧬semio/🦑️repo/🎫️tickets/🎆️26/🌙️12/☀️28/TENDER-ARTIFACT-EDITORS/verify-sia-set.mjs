import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
const local = file => import(pathToFileURL(process.cwd() + "/" + file));
const {encode,decode,formats}=await local("exchange.ts");
const {packProject,unpackProject}=await local("formats/project.ts");
const {prepareExport}=await local("inspection.ts");
const {document: fixture}=JSON.parse(readFileSync("🧪️tests/position-vat.json"));
const base={...fixture,currency:"CHF"};
const keys=["tendering","gaeb","x80","x81","onorm","pdf","layout","csv","xlsx","siaSet"];
const bytes=raw=>typeof raw==="string"?new TextEncoder().encode(raw):raw;
for(const de of [true,false]){
  for(const a of keys){
    const [first]=await decode(bytes(encode(base,a,de)),"source."+formats[a][1]);
    for(const b of keys){
      const [second]=await decode(bytes(encode(first,b,de)),"destination."+formats[b][1]);
      assert.deepEqual(second,base,a+" -> "+b);
    }
  }
  console.log(de?"de":"en",keys.length**2,"round trips");
}
const archive=encode(base,"siaSet",false);
writeFileSync(new URL("./🗑️generated/mixed.sia.zip",import.meta.url),archive);
const project=await packProject(base,new File([archive],"mixed.sia.zip"));
const {doc,original}=await unpackProject(project);
assert.deepEqual(doc,base);
assert.equal(original.name,"mixed.sia.zip");
assert.deepEqual(new Uint8Array(await original.arrayBuffer()),archive);
const items=Array.from({length:10000},(_,i)=>({...base.items[1+i%5],id:"i"+i,code:"01."+String(i+1)}));
const start=performance.now();
const result=await prepareExport({...base,items},"siaSet",true,false);
assert.deepEqual(result.reopened.changes,[]);
assert.equal(result.parts.reduce((n,row)=>n+row.count,0),items.length);
console.log("10000 items",result.parts.length,"parts",result.data.length,"bytes",Math.round(performance.now()-start),"ms");
