/** 🎹 Verifies native keyboard focus across opening refinement in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {duplicateSlab} from "./ifc-refine-budget-fixture.ts";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkRefineKeyboard({context,command,evaluate,until,downloadEvents,downloads,pause,click,run}) {
  const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/slab-openings.ifc");
  const input=Buffer.from(duplicateSlab(await readFile(fixture,"utf8")));
  const path=join(run,"two-slabs.ifc");
  await writeFile(path,input,{flag:"wx"});
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#refine-openings")?.hidden && !document.querySelector("#refine-openings")?.disabled');
  const activate=()=>command("input.performActions",{context,actions:[{type:"key",id:"ifc-refine-keys",actions:[
    {type:"keyDown",value:" "},{type:"keyUp",value:" "},
  ]}]});
  await command("browsingContext.activate",{context});
  const nativeControl=await evaluate('(()=>{const probe=document.createElement("button");probe.type="button";probe.id="ifc-keyboard-probe";probe.textContent="Keyboard control";probe.onclick=()=>probe.dataset.clicked="yes";document.body.appendChild(probe);probe.focus();return document.hasFocus()})()');
  await activate();
  const nativeClick=await evaluate('(()=>{const probe=document.querySelector("#ifc-keyboard-probe");const clicked=probe.dataset.clicked==="yes";probe.remove();return clicked})()');
  await evaluate('document.querySelector("#refine-openings").focus()');
  if(nativeClick) await activate();
  else await click("refine-openings");
  await until('document.querySelector("#status")?.textContent?.startsWith("Refining opening preview")');
  await until('!document.querySelector("#file")?.disabled');
  assert.equal(await evaluate('document.activeElement?.id'),"refine-openings");
  assert.equal(await evaluate('document.querySelector("#refine-openings").disabled'),false);
  if(nativeClick) await activate();
  else await click("refine-openings");
  await until('document.querySelector("#refine-openings")?.hidden && !document.querySelector("#file")?.disabled');
  assert.equal(await evaluate('document.activeElement?.id'),"view");
  await captureExactIfc({context,click,downloadEvents,downloads,pause,input});
  return {nativeControl,nativeClick,partialFocus:"refine-openings",completeFocus:"view",sha256:createHash("sha256").update(input).digest("hex")};
}
