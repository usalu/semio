/** 🦊 Loads edited authored body revisions and verifies native IFC Undo in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

const base=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc/🔥️energy");
const rows=[
  {file:"energy-4.ifc",language:"en",product:3289,prior:3243,loaded:"Body loaded."},
  {file:"energy-2x3.ifc",language:"de",product:16515,prior:16469,loaded:"Körper geladen."},
];

export async function checkSelectedBodies(controls){
  const {context,command,evaluate,until,set,click}=controls;
  const results=[];
  const focus='!document.querySelector("#focus-selection").disabled';
  const select=async id=>{
    await set("entity-search",String(id));
    const option='#entity option[value="'+id+'"]';
    await until("!!document.querySelector("+JSON.stringify(option)+")");
    await set("entity",String(id));
  };
  for(const row of rows){
    const fixture=resolve(base,row.file),original=await readFile(fixture);
    await set("language",row.language);
    const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
    assert.equal(nodes.length,1);
    await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[fixture]});
    if(await evaluate('document.querySelector("#replace-model").open'))await click("replace-model-confirm");
    await until('!document.querySelector("#entity-search")?.disabled');
    await select(row.product);
    assert.equal(await evaluate(focus),false);
    const name="Firefox current selected space";
    await set("name",name);
    await click("apply");
    await until('!document.querySelector("#undo").disabled');
    await click("selected-preview");
    const status='document.querySelector(\'#selected-preview + [role="status"]\')';
    await until(status+".textContent==="+JSON.stringify(row.loaded));
    assert.equal(await evaluate(focus),true);
    await click("focus-selection");
    await until('!document.querySelector("#download-preview")?.disabled');
    const pixels=await evaluate('(()=>{const c=document.querySelector("#view"),d=c.getContext("2d").getImageData(0,0,c.width,c.height).data;let n=0;for(let i=3;i<d.length;i+=4)if(d[i])n++;return n})()');
    assert.ok(pixels>100);
    await select(row.prior);
    assert.equal(await evaluate(focus),true);
    const edited=await captureExactIfc(controls);
    assert.ok(edited.includes(Buffer.from(name)));
    await click("undo");
    await until('!document.querySelector("#redo").disabled');
    await captureExactIfc({...controls,input:original});
    results.push({file:row.file,product:row.product,pixels,editedSha256:createHash("sha256").update(edited).digest("hex"),exactUndo:true,sha256:createHash("sha256").update(original).digest("hex")});
  }
  return results;
}
