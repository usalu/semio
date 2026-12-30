/** 🧵 Verifies the selected native reinforcing directrix in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkDirectrixRestart(c) {
  const {context,command,evaluate,until,set,click}=c;
  const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/reinforcing-assembly.ifc");
  const input=await readFile(path),sha256=createHash("sha256").update(input).digest("hex");
  assert.equal(sha256,"4ae0a9b011cd7b56d811afb49ff6aa469466c577ddb52f7ca2693183fa1c645a");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity-search")?.disabled');
  const diagnostic=await evaluate('document.querySelector("#diagnostic-title")?.textContent');
  assert.ok(diagnostic);
  const control='document.querySelector("#swept-directrix")';
  const pressed=control+'.getAttribute("aria-pressed")';
  const pixelCount='(()=>{const canvas=document.querySelector("#view");const pixels=canvas.getContext("2d").getImageData(0,0,canvas.width,canvas.height).data;let count=0;for(let i=0;i<pixels.length;i+=4)if(pixels[i]<80&&pixels[i+1]>150&&pixels[i+2]>150&&pixels[i+3]>200)count++;return count;})()';
  const pixels=[];
  for(const id of ["248","261"]){
    await set("entity-search",id);
    await until(`!!document.querySelector('#entity option[value="${id}"]')`);
    await set("entity",id);
    await until("!"+control+".disabled");
    assert.equal(await evaluate(pressed),"false");
    await until(pixelCount+"===0");
    if(id==="248"){
      await evaluate(control+'.click();document.querySelector("#cancel").click()');
      await until('document.querySelector("#status")?.textContent?.includes("Cancelled")');
      await until("!"+control+".disabled&&"+control+'.getAttribute("aria-disabled")!=="true"');
      await command("browsingContext.activate",{context});
      await evaluate(control+".focus()");
      assert.equal(await evaluate("document.hasFocus()"),true);
      assert.equal(await evaluate("document.activeElement==="+control),true);
      await evaluate('window.__directrixKeys=[]; for(const name of ["keydown","keyup","click"]){document.addEventListener(name,e=>{if(window.__directrixKeys.length<20)setTimeout(()=>window.__directrixKeys.push([e.type,e.key,e.code,e.target.id,e.defaultPrevented,document.hasFocus()]),0);},true);}');
      await command("input.performActions",{context,actions:[{type:"key",id:"directrix-keyboard",actions:[{type:"keyDown",value:"\uE00D"},{type:"keyUp",value:"\uE00D"}]}]});
      await command("input.releaseActions",{context});
    }else await click("swept-directrix");
    try{await until(pressed+'==="true"');}catch(error){console.log(JSON.stringify({id,events:await evaluate('JSON.stringify(window.__directrixKeys??[])')}));throw error;}
    await click("focus-selection");
    await until(pixelCount+">0");
    pixels.push(await evaluate(pixelCount));
    assert.equal(await evaluate('document.querySelector("#reference-axes").getAttribute("aria-pressed")'),"false");
    assert.equal(await evaluate('document.querySelector("#diagnostic-title").textContent'),diagnostic);
    await click("swept-directrix");
    await until(pressed+'==="false"');
    await until(pixelCount+"===0");
  }
  await set("language","de");
  const german=await evaluate(control+".textContent");
  assert.equal(german,"Gewählte geführte Mittellinie anzeigen");
  await captureExactIfc({...c,input});
  return {sha256,entities:["248","261"],pixels,german,keyboardRestart:true,exactDownload:true};
}
