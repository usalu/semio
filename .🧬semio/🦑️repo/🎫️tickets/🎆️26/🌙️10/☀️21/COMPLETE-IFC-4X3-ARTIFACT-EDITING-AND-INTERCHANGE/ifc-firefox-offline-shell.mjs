/** 🦊 Checks exact native history after the stock Firefox app shell loses its origin. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkOfflineShell(c,disconnect){
  const {context,command,click,evaluate,until,set}=c;
  await click("sample");
  await until('!!document.querySelector("#entity option[value=\'16\']")');
  await set("entity","16");
  const original=await captureExactIfc(c);
  await set("name","Offline draft in Firefox");
  await click("apply");
  await until('!document.querySelector("#undo")?.disabled');
  const edited=await captureExactIfc(c);
  assert.notDeepEqual(edited,original);
  await click("draft-save");
  await until('document.querySelector("#draft-status")?.textContent === "Local draft saved"');
  await until('!!navigator.serviceWorker?.controller');
  const interrupted=disconnect();
  try{
    await command("browsingContext.reload",{context,wait:"complete"});
    assert.ok(interrupted());
    await until('typeof document.querySelector("#file")?.onchange === "function"');
    await click("draft-resume");
    await until('document.querySelector("#draft-documents")?.options.length === 1');
    await set("draft-documents",await evaluate('document.querySelector("#draft-documents option").value'));
    await until('document.querySelector("#draft-revisions")?.options.length === 1');
    await set("draft-revisions","1");
    await click("draft-open");
    await until('document.querySelector("#draft-status")?.textContent.startsWith("Local draft restored")');
    await captureExactIfc({...c,input:edited});
    await click("undo");
    await until('!document.querySelector("#redo")?.disabled');
    await captureExactIfc({...c,input:original});
    return {priorDraft:true,offlineOrigin:true,exactUndo:true,editedSha256:createHash("sha256").update(edited).digest("hex")};
  }finally{disconnect(true);}
}
