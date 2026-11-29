import {session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
import {join} from "node:path";
const s = await session("en", "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/open/diag"));
s.page.on("console", m => { const t = m.text(); if (/error|warn|refus|command/i.test(t) && !/typed-operation/.test(t)) console.log("C", m.type(), t.slice(0, 300)); });
await s.page.route(/command-bar/, async route => {
  const res = await route.fetch(); let body = await res.text();
  body = body.replace("const commandId = address.commandId;", 'const commandId = address.commandId; console.log("ONCOMMAND " + commandId + " " + JSON.stringify(Object.keys(args ?? {})) + " owner=" + JSON.stringify(address.owner));');
  body = body.replace("if (target === null) return;", 'console.log("TARGET " + (target === null ? "null" : target.pluginId + "/" + target.instanceId)); if (target === null) return;');
  body = body.replace("if (!plugin.handleCommand) return;", 'console.log("HANDLE " + typeof plugin.handleCommand + " direct=" + (directBrowserActor !== null)); if (!plugin.handleCommand) return;');
  body = body.replace(".then((response) => {", '.then((response) => { console.log("RESP " + JSON.stringify(response).slice(0, 400));');
  body = body.replace(".catch((error) => {", '.catch((error) => { console.log("CATCH " + String(error).slice(0, 400));');
  body = body.replace("if (!isCurrentDialogOrigin(commandOrigin)) return;", 'console.log("ORIGIN " + isCurrentDialogOrigin(commandOrigin)); if (!isCurrentDialogOrigin(commandOrigin)) return;');
  body = body.replace("if (directBrowserActor !== null) {", 'console.log("DIRECT " + (directBrowserActor !== null)); if (directBrowserActor !== null) {');
  body = body.replace("if (!isCurrentEffectOwner(commandOwner)) return;", 'console.log("OWNER " + isCurrentEffectOwner(commandOwner)); if (!isCurrentEffectOwner(commandOwner)) return;');
  await route.fulfill({response: res, body});
});
s.page.on("console", m => { if (/^(ONCOMMAND|TARGET|ORIGIN|DIRECT|OWNER|HANDLE|RESP|CATCH)/.test(m.text())) console.log(m.text().slice(0, 300)); });
try {
  await s.boot();
  await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  const w = workbook(s);
  await s.page.waitForTimeout(3000);
  const wb = await w.partIndex("xl/workbook.xml");
  console.log("WB", wb);
  console.log("VIA", await w.stagedAction("insertSnapshotValue", {path: `/xmlParts/${wb}/document/root/children/0/children/-`, value: JSON.stringify({kind: "element", name: "sheet", attrs: [{name: "name", value: "Scratch"}], children: []}), valueEncoding: "json"}));
  await s.page.waitForTimeout(4000);
  console.log("SHEETS", JSON.stringify(await w.sheetLabels()), JSON.stringify((await s.notices()).slice(-3)));
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
