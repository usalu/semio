/** 🎹 Exercises trusted Firefox vertex measurement and actual native export. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { captureExactIfc } from "./ifc-firefox-native-download.mjs";
import spec from "./IFC4-INCH-MEASUREMENT-CASE.json" with { type: "json" };

export async function checkInchKeyboard(controls) {
  const { context, command, evaluate, until, set, click } = controls;
  const path = resolve(spec.fixture), input = await readFile(path);
  assert.equal(createHash("sha256").update(input).digest("hex"), spec.sha256);
  const { nodes } = await command("browsingContext.locateNodes", { context, locator: { type: "css", value: "#file" } });
  assert.equal(nodes.length, 1);
  await command("input.setFiles", { context, element: { sharedId: nodes[0].sharedId }, files: [path] });
  const enable = id => until('!!document.getElementById(' + JSON.stringify(id) + ')?.matches(":enabled")');
  await enable("entity-search");
  await set("entity-search", String(spec.product));
  await until('!!document.querySelector("#entity option[value=\\"71\\"]")');
  await set("entity", String(spec.product));
  await enable("isolate");
  await click("isolate");
  await until('document.querySelector("#status")?.textContent.includes("Isolated")');
  await set("view-direction", "front");
  await click("fit");
  await enable("download-preview");
  await click("measure");
  const shortcuts = () => evaluate('document.querySelector("#view").getAttribute("aria-keyshortcuts")');
  assert.match(await shortcuts(), /Enter/);
  assert.doesNotMatch(await shortcuts(), /(?:^| )V(?: |$)/);
  if (!await evaluate('document.querySelector("#measure-snap").matches(":enabled")')) await click("surface-edges");
  await enable("measure-snap");
  await click("measure-snap");
  await until('document.querySelector("#view").getAttribute("aria-keyshortcuts")?.includes("Shift+V")');
  await command("browsingContext.activate", { context });
  assert.equal(await evaluate('(()=>{const canvas=document.querySelector("#view");window.ifcKeys=[];canvas.addEventListener("keydown",event=>window.ifcKeys.push([event.key,event.shiftKey,event.isTrusted]));canvas.focus();return document.activeElement===canvas})()'), true);
  const key = async (value, shift = false) => {
    const press = [{ type: "keyDown", value }, { type: "keyUp", value }];
    const actions = shift ? [{ type: "keyDown", value: "\uE008" }, ...press, { type: "keyUp", value: "\uE008" }] : press;
    await command("input.performActions", { context, actions: [{ type: "key", id: "ifc-vertex-keyboard", actions }] });
  };
  const locator = 'document.querySelector("#measure-status").textContent';
  const status = () => evaluate(locator);
  const advance = async (shift = false) => {
    const before = await status();
    await key("v", shift);
    await until(locator + '!=='+JSON.stringify(before)+'&&'+locator+'.includes("Visible vertex")');
    return status();
  };
  const vertices = [];
  for (let count = 0; count < 16; count++) {
    const label = await advance();
    if (vertices.includes(label)) break;
    vertices.push(label);
  }
  const first = await advance(), second = await advance();
  assert.notEqual(first, second);
  assert.equal(await advance(true), first);
  const coordinate = label => {
    const match = /X (-?[0-9.]+) m, Y (-?[0-9.]+) m, Z (-?[0-9.]+) m/u.exec(label);
    assert.ok(match, label);
    return match.slice(1).map(Number);
  };
  const pair = vertices.flatMap(a => vertices.map(b => [a,b])).find(([a,b]) => {
    const [x,y,z] = coordinate(a), [u,v,w] = coordinate(b);
    return x === u && y === v && Math.abs(Math.abs(z-w) - spec.spansMetres[2]) < 1e-8;
  });
  assert.ok(pair);
  const choose = async label => {
    for (let attempt = 0; attempt <= vertices.length && await status() !== label; attempt++) await advance();
    assert.equal(await status(), label);
    assert.equal(await evaluate('document.querySelector("#measure-vertex-marker").hidden'), false);
    await key("\uE007");
  };
  await choose(pair[0]);
  await until('/original mesh vertex.*second/iu.test(' + locator + ')');
  await enable("download-preview");
  await choose(pair[1]);
  await until(locator + '.includes("3.048 m")');
  const english = await status();
  await set("language", "de");
  await until(locator + '.includes("3,048 m")');
  const german = await status();
  const events = JSON.parse(await evaluate('JSON.stringify(window.ifcKeys)'));
  assert.ok(events.some(([value, shift, trusted]) => value.toLowerCase() === "v" && shift && trusted));
  assert.equal(events.filter(([value,,trusted]) => value === "Enter" && trusted).length, 2);
  const bytes = await captureExactIfc({ ...controls, input });
  return { english, german, trustedKeys: events.filter(([, , trusted]) => trusted).length, fileSha256: createHash("sha256").update(bytes).digest("hex") };
}
