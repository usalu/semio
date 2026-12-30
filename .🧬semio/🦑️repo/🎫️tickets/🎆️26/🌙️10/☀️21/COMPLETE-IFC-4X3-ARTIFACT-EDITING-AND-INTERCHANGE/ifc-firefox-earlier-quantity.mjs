/** 📐 Verifies official IFC2x3 quantities and native download in Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

const quantityFixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
export const checkEarlierQuantity=c=>checkProperties(c,{
  path:quantityFixture,
  sha256:"c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885",
  entity:"44", expected:[["NetVolume","6437500000000378e-15"],["Depth","250e0"],["NetArea","25749999999991743e-15"]],
  english:/Parsed decimal · Project unit unresolved/u, german:/Gelesener Dezimalwert · Projekteinheit ungeklärt/u,
});
export const checkEarlierUnits=c=>checkProperties(c,{
  path:quantityFixture,sha256:"c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885",
  entity:"44",expected:[["NetVolume","6437500000000378e-15",/Project unit: m³$/u],["Depth","250e0",/Project unit: mm$/u],["NetArea","25749999999991743e-15",/Project unit: m²$/u]],
  german:/Projekteinheit: m²$/u,
});
export const checkEarlierDecimals=c=>checkProperties(c,{
  path:quantityFixture,sha256:"c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885",
  entity:"44",expected:[["NetVolume","6.437500000000378",/Project unit: m³$/u],["Depth","250",/Project unit: mm$/u],["NetArea","25.749999999991743",/Project unit: m²$/u]],
  german:/Projekteinheit: m²$/u,
});
export const checkEarlierReal=c=>checkProperties(c,{
  path:resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️nakagin-capsule-tower/🏢️nakagin-capsule-tower.ifc"),
  entity:"16976",expected:[["rotation","90"]],
  english:/IFCREAL · Binary64 approximation/u,german:/Binär64-Näherungswert/u,
});

export const checkEarlierPositiveMeasure=c=>checkProperties(c,{
  path:resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc"),
  sha256:"727fd6bdef74a7d0a059bc21c24f3c4666b125e80bda64753f19a26b7c6df51e",
  entity:"246",propertySet:"Pset_ElementShading",expected:[["Roughness","914.4"]],
  english:/IFCPOSITIVELENGTHMEASURE · Parsed decimal · Project unit: mm$/u,german:/Projekteinheit: mm$/u,
});

async function checkProperties(c,config) {
  const {context,command,evaluate,until,set,click}=c;
  const {path}=config;
  const input=await readFile(path);
  const sha256=createHash("sha256").update(input).digest("hex");
  if(config.sha256)assert.equal(sha256,config.sha256);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity")?.disabled');
  await set("entity",config.entity);
  await click("inspect-properties");
  await until('!!document.querySelector("#property-selector option")');
  const field='document.querySelector("#property-value")';
  const type='document.querySelector("#property-type").textContent';
  const values=[];
  for(const [name,value,english] of config.expected){
    const id=await evaluate(`Array.from(document.querySelectorAll("#property-selector option")).find(o=>o.textContent.includes(${JSON.stringify(name)}) && o.textContent.includes(${JSON.stringify(config.propertySet??"")}))?.value`);
    assert.ok(id,name);
    await set("property-selector",id);
    assert.equal(await evaluate(field+".value"),value);
    assert.equal(await evaluate(field+".readOnly"),true);
    assert.match(await evaluate(type),english??config.english);
    assert.equal(await evaluate('document.querySelector("#property-apply").disabled'),true);
    values.push(value);
  }
  await set("language","de");
  const german=await evaluate(type);
  assert.match(german,config.german);
  await captureExactIfc({...c,input});
  return {sha256,values,german,exactDownload:true};
}
