import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

const fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc");
const sha=bytes=>createHash("sha256").update(bytes).digest("hex");

export async function checkDepth(controls,{sourcePath=fixture,from="#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,3.);",to="#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,4.5);",entered="4,5",unit="m"}={}){
  const {context,command,evaluate,until,set,click}=controls;
  const source=await readFile(sourcePath);
  const edited=Buffer.from(source.toString().replace(from,to));
  assert.notDeepEqual(edited,source);
  await set("language","de");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[sourcePath]});
  await until('!document.querySelector("#entity")?.disabled');
  await set("entity","512");
  const raster=async()=>sha(await evaluate('document.querySelector("#view").toDataURL()'));
  const before=await raster();
  assert.equal(await evaluate('document.querySelector("#ifc-column-depth").labels[0].textContent'),"Extrusionstiefe ("+unit+")");
  await set("ifc-column-depth",entered);
  await click("ifc-column-depth-apply");
  const capture=async (button,input)=>{
    await until('!document.querySelector("#'+button+'").disabled');
    await until('!document.querySelector("#export").disabled');
    await captureExactIfc({...controls,input});
  };
  await capture("undo",edited);
  const after=await raster();
  assert.notEqual(after,before);
  await click("undo");
  await capture("redo",source);
  await click("redo");
  await until('document.querySelector("#redo").disabled');
  await capture("undo",edited);
  return {source:sha(source),edit:sha(edited),before,after,exactDownloadUndoRedo:true};
}
