/** 🔬️ Isolated redo probe: adds a node, undoes and redoes it by the given chords, dumps every console line per step. Usage: node redo-probe.mjs <out.txt> <chord,chord,...> */
import { writeFileSync } from "node:fs";
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";

const [out, chords = "Control+z,Control+y"] = process.argv.slice(2);
const app = APPS["2d"], dirs = { out: out + ".d", shots: out + ".d/shots" };
const browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, dirs); await x.init(); await x.boot(420000);
const lines = [];
await x.panel("Artifact", true); const g0 = await x.groupCount("Nodes");
const ad = await x.runAction("addNode", { x: 3.5, y: 3.5, z: 0 }, { verify: { pre: async () => g0, post: async p => (await x.groupCount("Nodes")) === p + 1 } });
lines.push(`add ${JSON.stringify(ad)} g0=${g0}`);
await x.page.evaluate(() => document.activeElement?.blur?.()); await x.page.mouse.move(...app.wheel ?? [520, 402]); await sleep(800);
for (const key of chords.split(",")) {
  const m = x.logs.length; await x.page.keyboard.press(key); const want = lines.length === 1 ? g0 : g0 + 1; const ms = await x.until(async () => (await x.groupCount("Nodes")) === (key.includes("z") && !key.includes("Shift") ? g0 : g0 + 1), 40000, 1000); await sleep(Number(process.env.GAP ?? 0)); lines.push(`waited ${ms}`);
  lines.push(`${key} -> nodes ${await x.groupCount("Nodes")}`, ...x.logs.slice(m).map(l => `  ${l.type} ${l.text.slice(0, 400)}`));
}
writeFileSync(out, lines.join("\n")); await browser.close();
