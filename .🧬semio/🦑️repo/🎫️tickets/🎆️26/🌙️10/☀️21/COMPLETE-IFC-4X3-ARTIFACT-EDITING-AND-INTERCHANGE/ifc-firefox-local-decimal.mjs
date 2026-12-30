/** 🧭 Checks native IFC4.3 scalar draft interpretation in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkIfc4x3LocalDecimal(c) {
  const {context,command,evaluate,until,set,click}=c;
  const path=fileURLToPath(new URL("./🗑️generated/ifc4x3-local-decimal-original.ifc",import.meta.url));
  const source=await readFile(path);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity")?.disabled && document.querySelector("#document-filename")?.textContent==="ifc4x3-local-decimal-original.ifc"');
  await set("entity","16");
  await click("inspect-properties");
  await until('!!document.querySelector("#property-selector option[value=\'17\']")');
  await set("property-selector","17");
  const submit=async (field,raw,button)=>{
    await set("language","de");
    await set(field,raw);
    await set("language","en");
    assert.equal(await evaluate('document.getElementById('+JSON.stringify(field)+').value'),raw);
    await click(button);
    await until('!document.querySelector("#export")?.disabled');
  };
  await submit("property-number","0,375","property-apply");
  const existing=await captureExactIfc(c);
  assert.match(existing.toString(),/^#17=.*IFCREAL\((?:0\.375|375\.E-3)\)/mu);
  await click("undo");
  await until('!document.querySelector("#redo")?.disabled');
  await captureExactIfc({...c,input:source});
  await click("redo");
  await until('document.querySelector("#redo")?.disabled && !document.querySelector("#undo")?.disabled');
  await captureExactIfc({...c,input:existing});
  await set("property-selector","18");
  await set("property-set-type","IFCREAL");
  await submit("property-number","-1,25","property-apply");
  const assigned=await captureExactIfc(c);
  assert.match(assigned.toString(),/^#18=.*IFCREAL\((?:-1\.25|-125\.E-2)\)/mu);
  await evaluate('document.querySelector("#create-property").open=true');
  await set("create-property-set","Draft Language");
  await set("create-property-name","New real");
  await set("create-property-type","IFCREAL");
  await submit("create-property-value","2,75","create-property-apply");
  const created=await captureExactIfc(c);
  assert.match(created.toString(),/IFCPROPERTYSINGLEVALUE\('New real',\$,IFCREAL\((?:2\.75|275\.E-2)\)/u);
  const output=fileURLToPath(new URL("./🗑️generated/ifc4x3-local-decimal-firefox.ifc",import.meta.url));
  await writeFile(output,created);
  return {values:[0.375,-1.25,2.75],sha256:createHash("sha256").update(created).digest("hex"),exactHistory:true};
}
