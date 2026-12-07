/** 🔬️ Two consecutive add/undo/redo cycles on one session, as the matrix runs them back to back. Usage: node redo-probe2.mjs <out.txt> <redoChord1> <redoChord2> */
import { writeFileSync } from "node:fs";
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";

const [out, c1 = "Control+Shift+z", c2 = "Control+y"] = process.argv.slice(2);
const app = APPS["2d"], dirs = { out: out + ".d", shots: out + ".d/shots" };
const browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, dirs); await x.init(); await x.boot(420000);
const lines = [];
const nodes = async () => x.groupCount("Nodes");
for (const redo of [c1, c2]) {
  await x.panel("Artifact", true); const g0 = await nodes();
  const ad = await x.runAction("addNode", { x: 3.5, y: 3.5, z: 0 }, { verify: { pre: async () => g0, post: async p => (await nodes()) === p + 1 } });
  lines.push(`add pass=${ad.pass} g0=${g0}`);
  await x.page.evaluate(() => document.activeElement?.blur?.()); await x.page.mouse.move(...app.wheel); await sleep(800);
  for (const [key, want] of [["Control+z", 0], [redo, 1]]) {
    const m = x.logs.length; await x.page.keyboard.press(key);
    const ms = await x.until(async () => (await nodes()) === g0 + want, 40000, 1000);
    lines.push(`${key} -> nodes ${await nodes()} want ${g0 + want} ms ${ms}`, ...x.logs.slice(m).map(l => `  ${l.type} ${l.text.slice(0, 400)}`));
    await x.page.mouse.move(...app.wheel);
  }
}
writeFileSync(out, lines.join("\n")); await browser.close();
