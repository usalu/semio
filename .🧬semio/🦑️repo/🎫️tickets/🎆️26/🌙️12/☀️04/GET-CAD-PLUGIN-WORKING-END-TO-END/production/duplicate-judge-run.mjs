/** 👯️ Duplicate of all 500 objects, judged: (1) first thing in a fresh session, (2) after a move and a colour, (3) after 60 s of rest. Objects, seconds, notices, every console line.
 * usage: duplicate-judge-run.mjs <url>   ONLY=fresh,edited,rested
 * Derived from large-edit-run.mjs: 🏗️ Everyday editing of a long document (the saved 500-object profile, each operation on its own copy): does it arrive whole, after how long, what is said.
 * usage: large-edit-run.mjs <url>   ONLY=duplicate,move,delete,colour,paste */
import { execFileSync } from "node:child_process";
import { rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { anchorDrawing } from "./drawn-points.mjs";

const url = process.argv[2], server = new URL(url).host, sleep = ms => new Promise(r => setTimeout(r, ms));
const shape = "#cad-play-shape .semio-world-3d-host", ORIGIN = "127.0.0.1:8793";
async function opened() {
  const dir = `${tmpdir()}/large-edit-${new URL(url).port}`;
  rmSync(dir, { recursive: true, force: true });
  execFileSync("cp", ["-cR", `${process.env.HOME}/.sbc/saved-sessions/edits500-fails`, dir]);
  for (const gone of ["Default/Cache", "Default/Code Cache", "SingletonLock", "SingletonCookie", "SingletonSocket"]) rmSync(`${dir}/${gone}`, { recursive: true, force: true });
  const context = await chromium.launchPersistentContext(dir, { channel: "chrome", headless: true, viewport: { width: 1400, height: 900 }, permissions: ["clipboard-read", "clipboard-write"], args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist", `--host-resolver-rules=MAP ${ORIGIN} ${server}`] });
  const page = anchorDrawing(await context.newPage()), lines = [];
  const from = Date.now();
  page.on("console", m => lines.push(`${((Date.now() - from) / 1000).toFixed(1)} ${m.type()} ${m.text().replace(/\s+/g, " ").slice(0, 900)}`));
  page.on("pageerror", e => lines.push(`${((Date.now() - from) / 1000).toFixed(1)} pageerror ${e.message.slice(0, 600)}`));
  const snap = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").map(i => ({ id: i.id, at: i.position.map(v => Math.round(v * 100) / 100).join(), color: i.color })), shape).catch(() => []);
  await page.goto(`http://${ORIGIN}/`);
  for (let t = Date.now(); Date.now() - t < 240000 && (await snap()).length < 500; ) await sleep(500);
  await sleep(6000);
  await page.evaluate(() => { window.__said = []; new MutationObserver(() => { for (const node of document.querySelectorAll("[role=alert],[role=status]")) { const said = (node.innerText ?? "").replace(/\s+/g, " ").replace(/Close$/, "").trim(); if (said && !/^(Saved in this browser\.|local only|Undo|Redo)$|Step: Ready|Matches:|selected/.test(said) && !window.__said.includes(said)) window.__said.push(said.slice(0, 300)); } }).observe(document.body, { subtree: true, childList: true, characterData: true }); });
  await page.mouse.click(680, 250); await sleep(600);
  return { dir, context, page, lines, snap, async close() { await context.close(); rmSync(dir, { recursive: true, force: true }); } };
}
/** Waits for `ok`, then says how long it took, or that it did not come. */
const wait = async (s, ok, ms = 180000) => { for (const t = Date.now(); Date.now() - t < ms; await sleep(250)) if (ok(await s.snap())) return `${((Date.now() - t) / 1000).toFixed(1)} s`; return null; };
const all = async s => { await s.page.keyboard.press("Meta+a"); for (let t = Date.now(); Date.now() - t < 60000; await sleep(300)) { const n = await s.page.evaluate(sel => JSON.parse(document.querySelector(sel).dataset.selectionJson ?? "{}").selectedIds?.length ?? 0, shape); if (n >= 500) return n; } return 0; };
const menu = async (s, root, name) => { await s.page.getByText(root, { exact: true }).first().click(); await sleep(900); await s.page.locator("[role^=menuitem]").filter({ hasText: new RegExp(`(?<![\\p{L}])${name}(?![\\p{L}])`, "u") }).last().click({ timeout: 15000 }); };
const undone = async (s, before) => { await s.page.mouse.click(680, 250); await sleep(500); await s.page.keyboard.press("Meta+z"); const took = await wait(s, now => JSON.stringify(now) === JSON.stringify(before), 120000); return took ? `one undo restores it (${took})` : `undo DID NOT restore (${(await s.snap()).length} objects)`; };
const cases = {
  async duplicate(s, before) { await all(s); await menu(s, "Actions", "Duplicate Object"); const took = await wait(s, now => now.length === 2 * before.length); return took ? `whole (${2 * before.length}) after ${took}, ${await undone(s, before)}` : `NOT whole: ${(await s.snap()).length} objects`; },
  async move(s, before) {
    await all(s);
    await s.page.locator("#cad-play-shape").getByText("Search", { exact: true }).click(); await sleep(700); await s.page.keyboard.type("move", { delay: 90 }); await sleep(900); await s.page.keyboard.press("Enter"); await sleep(1500);
    const step = () => s.page.evaluate(() => document.querySelector("#cad-play-shape [data-slot='window-tool-step-text']")?.innerText ?? "-");
    if (/Select/i.test(await step())) { await s.page.keyboard.press("Enter"); await sleep(1500); }
    const asked = await step();
    await s.page.mouse.click(120, 390); await sleep(1500); await s.page.mouse.click(200, 405);
    const took = await wait(s, now => now.length === before.length && now.filter((o, i) => o.at !== before[i].at).length === before.length, 180000);
    return took ? `all ${before.length} moved after ${took}, ${await undone(s, before)}` : `NOT moved: ${(await s.snap()).filter((o, i) => o.at !== before[i]?.at).length} of ${before.length} (step was "${asked}", now "${await step()}")`;
  },
  async delete(s, before) { await all(s); await s.page.keyboard.press("Delete"); const took = await wait(s, now => now.length === 0); return took ? `all gone after ${took}, ${await undone(s, before)}` : `NOT all gone: ${(await s.snap()).length} left`; },
  async colour(s, before) {
    await all(s);
    await sleep(2000); if (!await s.page.locator('[id$="color.input"]').count()) { await s.page.locator("[data-slot=panel-tab-button]").filter({ hasText: "Inspection" }).click(); await sleep(3000); }
    const field = s.page.locator('[id$="color.input"]').first();
    if (!await field.count()) { await s.page.screenshot({ path: `${tmpdir()}/large-colour.png` }); return "no colour field in the Inspection panel for the selection"; }
    await field.evaluate(e => { Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(e, "#ff8800"); e.dispatchEvent(new Event("input", { bubbles: true })); e.dispatchEvent(new Event("change", { bubbles: true })); });
    const took = await wait(s, now => now.every(o => o.color === "#ff8800"), 120000);
    return took ? `all recoloured after ${took}, ${await undone(s, before)}` : `NOT all: ${(await s.snap()).filter(o => o.color === "#ff8800").length} of ${before.length}`;
  },
  async paste(s, before) {
    /* a box dragged over part of the objects: the drawing area holds the older ones at its left */
    const chosen = () => s.page.evaluate(sel => JSON.parse(document.querySelector(sel).dataset.selectionJson ?? "{}").selectedIds?.length ?? 0, shape);
    let marked = 0;
    for (const right of [110, 140, 180]) {
      await s.page.mouse.click(680, 250); await sleep(800); await s.page.keyboard.down("Shift"); await s.page.mouse.move(12, 150); await s.page.mouse.down(); await s.page.mouse.move(right, 430, { steps: 10 }); await s.page.mouse.up(); await s.page.keyboard.up("Shift"); await sleep(8000);
      marked = await chosen(); if (marked >= 40) break;
    }
    if (!marked) return "the script could not select a part with a dragged box";
    await s.page.keyboard.press("Meta+c"); await sleep(8000); await s.page.keyboard.press("Meta+v");
    const took = await wait(s, after => after.length >= before.length + marked);
    return took ? `${marked} selected, copied and pasted whole after ${took} (${(await s.snap()).length}), ${await undone(s, before)}` : `${marked} selected, NOT pasted whole: ${(await s.snap()).length - before.length} arrived`;
  },
};
const duplicate = async (s, name) => {
  const before = (await s.snap()).length;
  const picked = await all(s);
  s.lines.push(`--- duplicate now, ${picked} selected`);
  await menu(s, "Actions", "Duplicate Object");
  const took = await wait(s, now => now.length === 2 * before);
  await sleep(3000);
  const told = await s.page.evaluate(() => (window.__said ?? []).join(" ; "));
  const file = new URL(`./duplicate-${new URL(url).port}-${name}.txt`, import.meta.url);
  writeFileSync(file, s.lines.join("\n") + "\n");
  console.log(`${name}: ${took ? `whole after ${took}` : "NOT whole"}, ${picked} selected, ${before} → ${(await s.snap()).length} objects | told: ${told || "nothing"}`);
  for (const line of s.lines.filter(l => /read lease|command-stalled|stood at|publication-stalled|demand-exceeds-turn|trapped|fault|InvariantViolated/i.test(l)).slice(0, 8)) console.log(`   ${line.slice(0, 500)}`);
};
for (const name of (process.env.ONLY ?? "fresh,edited,rested").split(",")) {
  let s;
  try {
    s = await opened();
    if (name === "edited") {
      console.log(`   before it, move: ${await cases.move(s, await s.snap())}`);
      await s.page.mouse.click(680, 250); await sleep(600);
      console.log(`   before it, colour: ${await cases.colour(s, await s.snap())}`);
      await s.page.mouse.click(680, 250); await sleep(600);
    }
    if (name === "rested") await sleep(60000);
    await duplicate(s, name);
  } catch (error) {
    console.log(`${name}: could not run: ${error.message.split("\n")[0].slice(0, 200)}`);
  }
  await s?.close().catch(() => {});
}
