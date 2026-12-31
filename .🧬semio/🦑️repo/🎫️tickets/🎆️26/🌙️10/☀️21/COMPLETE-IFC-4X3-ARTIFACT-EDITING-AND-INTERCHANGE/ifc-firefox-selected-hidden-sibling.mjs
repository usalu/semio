/** 🦊 Loads bounded selected bodies while stock Firefox keeps a sibling hidden. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { captureExactIfc } from "./ifc-firefox-native-download.mjs";
import contract from "./IFC-SELECTED-HIDDEN-SIBLING-CASE.json" with { type: "json" };

const base = resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc/🔥️energy");
const hash = input => createHash("sha256").update(input).digest("hex");

export async function checkSelectedHiddenSibling(controls) {
  const { context, command, evaluate, until, set, click } = controls;
  const results = [];
  const enable = id => until('!!document.getElementById(' + JSON.stringify(id) + ')?.matches(":enabled")');
  const select = async id => {
    await set("entity-search", "#" + id);
    const option = '#entity option[value="' + id + '"]';
    await until("!!document.querySelector(" + JSON.stringify(option) + ")");
    await set("entity", String(id));
  };
  const rows = process.argv.includes("--r362-first-only") ? contract.cases.slice(0, 1) : contract.cases;
  for (const row of rows) {
    await set("language", row.language);
    const path = resolve(base, row.fixture), bytes = await readFile(path);
    assert.equal(hash(bytes), row.source);
    const { nodes } = await command("browsingContext.locateNodes", { context, locator: { type: "css", value: "#file" } });
    assert.equal(nodes.length, 1);
    await command("input.setFiles", { context, element: { sharedId: nodes[0].sharedId }, files: [path] });
    if (await evaluate('document.querySelector("#replace-model").open')) await click("replace-model-confirm");
    await enable("entity-search");
    await select(row.sibling);
    await enable("hide-selection");
    await click("hide-selection");
    await until('document.querySelector("#hide-selection").getAttribute("aria-pressed")==="true"');
    await select(row.product);
    await enable("selected-preview");
    await command("browsingContext.activate", { context });
    if (process.argv.includes("--r362-key-diagnostic")) {
      const probe = '(()=>{const app=document.querySelector("#selected-preview"),plain=document.createElement("button");plain.type="button";plain.textContent="Plain test button";document.body.append(plain);window.selectedKeyDiagnostics=[];for(const [kind,element] of [["plain",plain],["selected",app]])for(const type of ["keydown","keypress","keyup","click"])document.addEventListener(type,event=>{if(event.target===element)window.selectedKeyDiagnostics.push([kind,type,event.key,event.isTrusted,event.defaultPrevented])});window.plainTestButton=plain;return true})()';
      assert.equal(await evaluate(probe), true);
      const press = async () => {
        const value = "\uE006";
        await command("input.performActions", { context, actions: [{ type: "key", id: "selected-preview-key", actions: [{ type: "keyDown", value }, { type: "keyUp", value }] }] });
      };
      await evaluate("window.plainTestButton.focus()");
      await press();
      await evaluate('document.querySelector("#selected-preview").focus()');
      await press();
      const details = JSON.parse(await evaluate('JSON.stringify({events:window.selectedKeyDiagnostics,focus:document.activeElement?.id,selectedStatus:document.querySelector(\'#selected-preview + [role="status"]\').textContent})'));
      return [{ fixture: row.fixture, details }];
    }
    let activation;
    if (process.argv.includes("--r362-selected-keyboard")) {
      assert.equal(await evaluate('(()=>{const b=document.querySelector("#selected-preview");window.selectedKey=null;b.addEventListener("keydown",event=>window.selectedKey=[event.key,event.code,event.location,event.isTrusted],{once:true});b.scrollIntoView({block:"center"});b.focus();return document.activeElement===b})()'), true);
      const value = row.language === "en" ? "\uE006" : " ";
      await command("input.performActions", {
        context, actions: [{ type: "key", id: "selected-preview-key", actions: [{ type: "keyDown", value }, { type: "keyUp", value }] }],
      });
      activation = JSON.parse(await evaluate('JSON.stringify(window.selectedKey)'));
      assert.equal(activation?.[0], row.language === "en" ? "Enter" : " ");
      assert.equal(activation?.[3], true);
      console.log(JSON.stringify({selectedPreviewKey:activation,fixture:row.fixture}));
    } else {
      const center = JSON.parse(await evaluate('(()=>{const b=document.querySelector("#selected-preview");b.scrollIntoView({block:"center"});const r=b.getBoundingClientRect();return JSON.stringify([Math.floor(r.x+r.width/2),Math.floor(r.y+r.height/2)])})()'));
      await command("input.performActions", {
        context,
        actions: [{ type: "pointer", id: "selected-preview-pointer", parameters: { pointerType: "mouse" }, actions: [
          { type: "pointerMove", x: center[0], y: center[1] },
          { type: "pointerDown", button: 0 }, { type: "pointerUp", button: 0 },
        ] }],
      });
    }
    const status = 'document.querySelector(\'#selected-preview + [role="status"]\').textContent';
    const loading = row.language === "en" ? "Loading body …" : "Körper wird geladen …";
    await until("(" + status + "?.length > 0) && (" + status + "!==" + JSON.stringify(loading) + ")");
    assert.equal(await evaluate(status), row.language === "en" ? "Body loaded." : "Körper geladen.");

    await enable("focus-selection");
    assert.equal(await evaluate("document.activeElement.id"), "focus-selection");
    const individual = process.argv.includes("--r363-individual");
    if (individual) {
      const loaded = row.language === "en" ? "Body loaded." : "Körper geladen.";
      const load = async () => {
        await enable("selected-preview");
        await click("selected-preview");
        await until(status + "===" + JSON.stringify(loaded));
      };
      await click("hide-selection");
      await until('document.querySelector("#hide-selection").getAttribute("aria-pressed")==="true"');
      await select(row.next);
      await load();
      await select(row.product);
      assert.equal(await evaluate('document.querySelector("#selected-preview").disabled'), true);
      assert.equal(await evaluate('document.querySelector("#hide-selection").textContent'), row.language === "en" ? "Show selection" : "Auswahl einblenden");
      await enable("hide-selection");
      await click("hide-selection");
      await enable("selected-preview");
      assert.equal(await evaluate('document.querySelector("#focus-selection").disabled'), true);
      await load();
      await enable("focus-selection");
    }
    await select(row.sibling);
    assert.equal(await evaluate('document.querySelector("#hide-selection").getAttribute("aria-pressed")'), "true");
    assert.equal(await evaluate('document.querySelector("#focus-selection").disabled'), true);
    await click("show-hidden");
    await until('document.querySelector("#show-hidden").hidden');
    await select(row.product);
    await enable("focus-selection");
    const exported = await captureExactIfc({ ...controls, input: bytes });
    results.push({ fixture: row.fixture, product: row.product, hiddenSibling: row.sibling, individual, activation, fileSha256: hash(exported) });
  }
  return results;
}
