/** 🧭 Checks camera and native source after stock Firefox reload and local draft reopen. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkDraftCamera(c){
  const {context,command,evaluate,until,set,click}=c;
  const frame=async()=>{
    await until('document.querySelector("#frame-controls").hidden && !document.querySelector("#download-preview").disabled');
    const data=await evaluate('new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done(document.querySelector("#view").toDataURL()))))');
    return createHash("sha256").update(data).digest("hex");
  };
  await click("sample");
  await until('!document.querySelector("#download-preview").disabled');
  const original=await captureExactIfc(c);
  await set("view-direction","top");
  await click("plus");
  await evaluate('document.querySelector("#view").focus(); true');
  await command("input.performActions",{context,actions:[{type:"key",id:"camera-pan",actions:[
    {type:"keyDown",value:"\uE008"},{type:"keyDown",value:"\uE012"},{type:"keyUp",value:"\uE012"},{type:"keyUp",value:"\uE008"}
  ]}]});
  const saved=await frame();
  await click("draft-save");
  await until('document.querySelector("#draft-status").textContent === "Local draft saved"');
  await set("view-direction","front");
  assert.notEqual(await frame(),saved);
  await command("browsingContext.reload",{context,wait:"complete"});
  await set("language","en");
  await until('typeof document.querySelector("#file")?.onchange === "function"');
  await click("draft-resume");
  await until('document.querySelector("#draft-documents").options.length === 1');
  const documentId=await evaluate('document.querySelector("#draft-documents option").value');
  await set("draft-documents",documentId);
  await until('document.querySelector("#draft-revisions").options.length === 1');
  await set("draft-revisions","1");
  await click("draft-open");
  await until('document.querySelector("#draft-status").textContent.startsWith("Local draft restored")');
  assert.equal(await evaluate('document.querySelector("#view-direction").value'),"top");
  assert.equal(await frame(),saved);
  assert.equal(await evaluate('document.querySelector("#undo").disabled'),true);
  await captureExactIfc({...c,input:original});
  return {view:"top",frameSha256:saved,nativeSourceExact:true,emptyModelHistory:true};
}
