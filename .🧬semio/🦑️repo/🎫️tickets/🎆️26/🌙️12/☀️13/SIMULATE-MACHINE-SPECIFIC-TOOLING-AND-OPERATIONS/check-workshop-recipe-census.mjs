import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
const stem="✏️s/🔌️plugins/🏭️process/🧩️extensions";
const files=await Array.fromAsync(new Bun.Glob("*/🧩️component/🔣️.json").scan({cwd:stem}));
const catalogues=[], inventory=new Map();
let checked=0;
for(const rel of files){
  const dir=rel.split("/")[0];
  const code=await readFile(stem+"/"+dir+"/🦀️.rs","utf8");
  const document=JSON.parse(await readFile(stem+"/"+rel,"utf8"));
  const payload=document.contributions?.topicContributions?.find(row=>row.payload?.machinesJson)?.payload;
  if(!payload)continue;
  const mirror=document.manifest.topicContributions.find(row=>row.payload?.machinesJson).payload;
  assert.equal(payload.machinesJson,mirror.machinesJson,dir+" manifest and contribution");
  const pack=await readFile(stem+"/"+dir+"/🧩️component/🛂️.descriptor.semio");
  assert(pack.includes(Buffer.from(payload.machinesJson)),dir+" packed catalogue");
  const machines=JSON.parse(payload.machinesJson);
  const positions=[...code.matchAll(/\bmachine\(\s*"([^"]+)"/g)];
  const count=machines.reduce((sum,m)=>sum+m.capabilities.length,0);
  let groupChecked=0;
  for(const [i,position] of positions.entries()){
    const machine=machines.find(m=>m.id===position[1]);
    if(!machine)continue;
    const block=code.slice(position.index,positions[i+1]?.index);
    const caps=[...block.matchAll(/\bcapability\(\s*"([^"]+)"/g)];
    for(const [k,capPos] of caps.entries()){
      const cap=machine.capabilities.find(c=>c.id===capPos[1]);
      if(!cap)continue;
      const variant=block.slice(capPos.index,caps[k+1]?.index).match(/MeasureRecipe::(\w+)/)?.[1];
      assert(variant,machine.id+"."+cap.id+" missing Rust recipe");
      const actual=variant[0].toLowerCase()+variant.slice(1);
      assert.equal(actual,cap.recipe.recipe,machine.id+"."+cap.id);
      if(!inventory.has(actual))inventory.set(actual,[]);
      inventory.get(actual).push(machine.id+"."+cap.id);
      groupChecked++;
    }
  }
  assert.equal(groupChecked,count,dir+" Rust-to-descriptor recipe count");
  catalogues.push([payload.moduleId,machines.length,count]);
  checked+=groupChecked;
}
assert.equal(catalogues.length,4);
const order=[...inventory].sort(([a],[b])=>a.localeCompare(b,"en"));
const report=["# Workshop Recipe Census","","All "+checked+" recipes match by machine and capability in the Rust source and in both copies of the packed catalogue. This census locates the inputs for the next physical admission, preview and replay audits.","","| Catalogue | Machines | Capabilities |","| --- | ---: | ---: |",...catalogues.map(row=>"| "+row.join(" | ")+" |"),"","| Recipe | Uses | Installed capabilities |","| --- | ---: | --- |",...order.map(([recipe,list])=>"| "+recipe+" | "+list.length+" | "+list.join(", ")+" |"),""].join("\n");
if(Bun.argv[2])await writeFile(Bun.argv[2],report);
console.log("Verified "+checked+" direct catalogue recipes and "+catalogues.length+" immutable packed copies");
