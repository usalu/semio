/** 🧱 Verifies native Structural preview and exact draft STEP in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkCleanStructuralDraft(c){
  const {context,command,evaluate,until,set,click}=c;
  const file=resolve(root,"🧪️fixtures/official-cert/Building-Structural.ifc"),source=await readFile(file);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[file]});
  const select=async()=>{
    await until('!document.querySelector("#entity-search")?.disabled');
    await set("entity-search","69");
    await until('!!document.querySelector(\'#entity option[value="69"]\')');
    await set("entity","69");
    assert.equal(await evaluate('document.querySelector("#focus-selection").disabled'),false);
  };
  const frame=async()=>{
    await until('document.querySelector("#frame-controls").hidden && !document.querySelector("#download-preview").disabled');
    const data=await evaluate('new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done(document.querySelector("#view").toDataURL()))))');
    return createHash("sha256").update(data).digest("hex");
  };
  await select();
  const saved=await frame();
  await click("draft-save");
  await until('document.querySelector("#draft-status").textContent === "Local draft saved"');
  await command("browsingContext.reload",{context,wait:"complete"});
  await set("language","en");
  await until('typeof document.querySelector("#file")?.onchange === "function"');
  await click("draft-resume");
  await until('document.querySelector("#draft-documents").options.length === 1');
  await set("draft-documents",await evaluate('document.querySelector("#draft-documents option").value'));
  await until('document.querySelector("#draft-revisions").options.length === 1');
  await set("draft-revisions","1");
  await click("draft-open");
  await until('document.querySelector("#draft-status").textContent.startsWith("Local draft restored")');
  await select();
  assert.equal(await frame(),saved);
  assert.equal(await evaluate('document.querySelector("#undo").disabled'),true);
  await captureExactIfc({...c,input:source});
  return {entity:69,frameSha256:saved,nativeSourceExact:true,noModelEdits:true};
}
