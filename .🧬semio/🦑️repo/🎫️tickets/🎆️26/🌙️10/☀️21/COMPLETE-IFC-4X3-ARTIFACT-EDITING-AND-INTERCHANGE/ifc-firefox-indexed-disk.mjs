/** 🧭 Checks placed and mapped indexed swept-disk previews in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFile} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {sweptDiskFixture} from "./ifc-straight-swept-disk-fixture.ts";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkIndexedDisk(c) {
  const {context,command,evaluate,until,set,click}=c;
  const before=sweptDiskFixture(true);
  const input=Buffer.from(before.replace("#4012=IFCPOLYLINE((#4010,#4011));","#4012=IFCINDEXEDPOLYCURVE(#4013,(IFCLINEINDEX((1,2))),.F.);\n#4013=IFCCARTESIANPOINTLIST3D(((0.,0.,0.),(3000.,4000.,0.)),$);"));
  const sha256=createHash("sha256").update(input).digest("hex");
  assert.equal(sha256,"0092d5efc4786f051cb1449ce5af5c17b2def82665c7d17acf496d8688eefb75");
  const path=fileURLToPath(new URL("./🗑️generated/firefox-indexed-straight-disk.ifc",import.meta.url));
  await writeFile(path,input);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('document.querySelector("#status")?.textContent==="Ready · 0 diagnostics"');
  const opaque='(()=>{const canvas=document.querySelector("#view");const pixels=canvas.getContext("2d").getImageData(0,0,canvas.width,canvas.height).data;let count=0;for(let i=3;i<pixels.length;i+=4)if(pixels[i])count++;return count;})()';
  const ready='!document.querySelector("#download-preview")?.disabled';
  await click("fit");
  await until(ready);
  const placed=await evaluate(opaque);
  assert.ok(placed>500);
  await set("entity","4003");
  await click("type-preview");
  await until('document.querySelector("#status")?.textContent?.includes("Type geometry · #4003")');
  await click("fit");
  await until(ready);
  const mapped=await evaluate(opaque);
  assert.ok(mapped>500);
  await captureExactIfc({...c,input});
  return {sha256,placed,mapped,exactDownload:true};
}
