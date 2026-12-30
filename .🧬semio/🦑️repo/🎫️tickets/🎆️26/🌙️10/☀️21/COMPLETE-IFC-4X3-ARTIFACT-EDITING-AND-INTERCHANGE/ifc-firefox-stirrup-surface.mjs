/** 🧷 Verify the official stirrup occurrence and mapped type in stock Firefox. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { captureExactIfc } from "./ifc-firefox-native-download.mjs";

export async function checkStirrupSurface(c) {
  const { context, command, evaluate, until, set, click } = c;
  const file = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/reinforcing-stirrup.ifc");
  const source = await readFile(file);
  assert.equal(createHash("sha256").update(source).digest("hex"), "b8905c4bf6dcc18dbb8c0893c3f32327d2e8cff3059f1ee674264afa17267763");
  await evaluate('(()=>{const p=CanvasRenderingContext2D.prototype,f=p.fill,l=p.lineTo;p.fill=function(...a){window.__stirrupFill=(window.__stirrupFill||0)+1;return f.apply(this,a)};p.lineTo=function(...a){if(this.strokeStyle==="#00d8e8")window.__stirrupLine=(window.__stirrupLine||0)+1;return l.apply(this,a)}})()');
  const { nodes } = await command("browsingContext.locateNodes", { context, locator: { type: "css", value: "#file" } });
  await command("input.setFiles", { context, element: { sharedId: nodes[0].sharedId }, files: [file] });
  await until('!document.querySelector("#entity-search")?.disabled');
  await set("entity-search", "221");
  await until('!!document.querySelector(\'#entity option[value="221"]\')');
  await set("entity", "221");
  await until('!document.querySelector("#focus-selection")?.disabled');
  await evaluate('window.__stirrupFill=0');
  await click("focus-selection");
  await until('window.__stirrupFill>10');
  await until('!document.querySelector("#swept-directrix")?.disabled');
  await click("swept-directrix");
  await until('document.querySelector("#swept-directrix")?.getAttribute("aria-pressed")==="true" && window.__stirrupLine>13');
  await click("swept-directrix");
  await until('document.querySelector("#swept-directrix")?.getAttribute("aria-pressed")==="false"');
  await set("entity-search", "210");
  await until('!!document.querySelector(\'#entity option[value="210"]\')');
  await set("entity", "210");
  await until('!document.querySelector("#type-preview")?.disabled');
  await evaluate('window.__stirrupFill=0');
  await click("type-preview");
  await until('document.querySelector("#type-preview")?.textContent?.includes("Return to model") && window.__stirrupFill>10');
  await captureExactIfc({ ...c, input: source });
  return { occurrence: 221, type: 210, exactSource: true, sourceSha256: createHash("sha256").update(source).digest("hex") };
}
