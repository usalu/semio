/** ⌨️ Verifies trusted native Undo handling during a replacement decision. */
import assert from "node:assert/strict";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkModalHistory(c){
  const {context,command,evaluate,until,set,click}=c;
  const exportIfc=input=>captureExactIfc({...c,input});
  const pressUndo=()=>command("input.performActions",{context,actions:[{
    type:"key",id:"ifc-modal-history",actions:[
      {type:"keyDown",value:"\uE009"},
      {type:"keyDown",value:"z"},
      {type:"keyUp",value:"z"},
      {type:"keyUp",value:"\uE009"},
    ],
  }]});
  await click("sample");
  await until('!document.querySelector("#export")?.disabled');
  await set("entity","16");
  const original=await exportIfc();
  const next=Buffer.from(original.toString().replace("Demo Wall","Modal workflow wall"));
  assert.notDeepEqual(next,original);
  await set("name","Modal workflow wall");
  await click("apply");
  await until('!document.querySelector("#undo")?.disabled');
  await exportIfc(next);
  await set("new-edition","IFC4X3_ADD2");
  await click("new-document");
  await until('document.querySelector("#replace-model")?.open');
  await evaluate('document.addEventListener("keydown",event=>{if(event.isTrusted&&event.ctrlKey&&event.key.toLowerCase()==="z")document.documentElement.dataset.modalUndo=String(+(document.documentElement.dataset.modalUndo??0)+1);},true)');
  await pressUndo();
  await until('document.documentElement.dataset.modalUndo==="1"');
  assert.equal(await evaluate('document.querySelector("#replace-model")?.open'),true);
  await click("replace-model-keep");
  await until('!document.querySelector("#replace-model")?.open && !document.querySelector("#export")?.disabled');
  await exportIfc(next);
  await evaluate('document.querySelector("#view").focus()');
  await pressUndo();
  await until('document.documentElement.dataset.modalUndo==="2" && !document.querySelector("#redo")?.disabled');
  await exportIfc(original);
  return {trustedKeyboard:true,exactHistory:true};
}
