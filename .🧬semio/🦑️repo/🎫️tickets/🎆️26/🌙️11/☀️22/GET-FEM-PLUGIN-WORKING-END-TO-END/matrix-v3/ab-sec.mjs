/** 🩻️ After addNode, traces why Ctx.refId("Sections") yields no id. */
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const out = fileURLToPath(new URL("../🗑️generated/addbar/sec/", import.meta.url));
const browser = await chromium.launch();
const x = new Ctx(APPS["2d"], browser, { out, shots: out + "shots" });
await x.init(); await x.boot(240000);
const trace = async tag => {
  await x.panel("Artifact", true); const ok = await x.expandGroup("Sections"); const re = / Section$/;
  const keyed = await x.rowLoc(re).evaluateAll(es => es.map(e => e.id)); const texts = await x.rowLoc(re).allInnerTexts();
  console.log(tag, "expanded", ok, "keyed", JSON.stringify(keyed), "texts", JSON.stringify(texts));
  const r = await x.refId("Sections"); console.log(tag, "refId", r, "sel", JSON.stringify(await x.selection()));
};
await trace("BASE");
const pre = await x.groupCount("Nodes");
console.log("addNode", JSON.stringify(await x.runAction("addNode", { x: 2, y: 2, z: 0 }, { verify: { pre: async () => pre, post: async p => (await x.groupCount("Nodes")) > p } })));
await trace("AFTER");
for (const [g, n] of [["Nodes", 0], ["Nodes", 1], ["Materials", 0]]) console.log("seq", g, await x.refId(g, n));
const dbg = async tag => console.log(tag, "hdr", await x.artTree().getByRole("button", { name: /^Sections( \(\d+\))?$/ }).count(), "rows", await x.rowLoc(/ Section$/).count(), "ids", JSON.stringify(await x.entityIds("Sections")), "rows2", await x.rowLoc(/ Section$/).count());
await dbg("D1");
const s1 = await x.refId("Sections", 0); console.log("sections refId", s1);
await dbg("D2");
await x.page.screenshot({ path: out + "shots/after.png" });
console.log("tree", (await x.artTree().innerText()).split("\n").slice(0, 60).join(" | "));
await browser.close();
