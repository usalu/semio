/** 📏️ Commands that name every selected object, with 150, 250 and 500 selected: a gumball drag, an arrow nudge, and with 500 a colour and a layer change.
 * Does the document change, and if not, is the person told. usage: command-size-run.mjs <url>   ONLY=165,265,500 */
import { execFileSync } from "node:child_process";
import { readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { anchorDrawing } from "./drawn-points.mjs";

const url = process.argv[2], server = new URL(url).host, sleep = ms => new Promise(r => setTimeout(r, ms));
const shape = "#cad-play-shape .semio-world-3d-host", flags = ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"];
const full = JSON.parse(readFileSync(new URL("./full-copy-500.json", import.meta.url), "utf8"));
async function opened(size) {
  const dir = `${tmpdir()}/command-size-${new URL(url).port}`, long = size === 500;
  rmSync(dir, { recursive: true, force: true });
  if (long) {
    execFileSync("cp", ["-cR", `${process.env.HOME}/.sbc/saved-sessions/edits500-fails`, dir]);
    for (const gone of ["Default/Cache", "Default/Code Cache", "SingletonLock", "SingletonCookie", "SingletonSocket"]) rmSync(`${dir}/${gone}`, { recursive: true, force: true });
  }
  const context = await chromium.launchPersistentContext(dir, { channel: "chrome", headless: true, viewport: { width: 1400, height: 900 }, args: [...flags, ...(long ? [`--host-resolver-rules=MAP 127.0.0.1:8793 ${server}`] : [])] });
  const page = anchorDrawing(await context.newPage()), lines = [];
  page.on("console", m => { if (["error", "warning"].includes(m.type())) lines.push(m.text().replace(/\s+/g, " ").slice(0, 400)); });
  const snap = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").map(i => ({ id: i.id, at: i.position.map(v => Math.round(v * 100) / 100).join(), color: i.color })), shape).catch(() => []);
  const selected = () => page.evaluate(sel => JSON.parse(document.querySelector(sel).dataset.selectionJson ?? "{}").selectedIds?.length ?? 0, shape);
  await page.goto(long ? "http://127.0.0.1:8793/" : url);
  for (let t = Date.now(); Date.now() - t < 240000 && (await snap()).length < (long ? 500 : 15); ) await sleep(500);
  await sleep(5000);
  await page.mouse.click(680, 250); await sleep(500);
  if (!long) {
    await page.getByText("New document", { exact: true }).click(); await sleep(7000); await page.mouse.click(680, 250); await sleep(500);
    const part = structuredClone(full); const held = part.models.find(m => m.id === "spatial.shape").semioModel; held.elements = held.elements.slice(0, size - 15);
    await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click(); await page.locator("#cad-play-shape").getByPlaceholder("Search entries").fill("port"); await sleep(600);
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("button", { name: "Import CAD File" }).click()]);
    await chooser.setFiles({ name: "part.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(part)) });
    for (let t = Date.now(); Date.now() - t < 120000 && (await snap()).length < size; ) await sleep(500);
    await sleep(5000); await page.keyboard.press("Escape"); await page.mouse.click(680, 250); await sleep(500);
  }
  await page.evaluate(() => { window.__said = []; new MutationObserver(() => { for (const node of document.querySelectorAll("[role=alert],[role=status]")) { const said = (node.innerText ?? "").replace(/\s+/g, " ").replace(/Close$/, "").trim(); if (said && !/^(Saved in this browser\.|local only|Undo|Redo)$|Step: Ready|Matches:|selected|Unsaved|Saving in/.test(said) && !window.__said.includes(said)) window.__said.push(said.slice(0, 300)); } }).observe(document.body, { subtree: true, childList: true, characterData: true }); });
  return { dir, context, page, lines, snap, selected, async close() { await context.close(); rmSync(dir, { recursive: true, force: true }); } };
}
const changedIn = async (s, before, key, ms = 25000) => { let n = 0; for (const t = Date.now(); Date.now() - t < ms; await sleep(300)) { const now = await s.snap(); n = now.filter((o, i) => o[key] !== before[i]?.[key]).length; if (n >= before.length) break; } return n; };
const report = async (s, name, before, changed) => {
  await sleep(1500);
  const told = await s.page.evaluate(() => (window.__said ?? []).splice(0).join(" ; "));
  const fault = s.lines.splice(0).filter(l => /command|too|large|capacity|bytes|refus|fail|fault|limit/i.test(l))[0];
  console.log(`${before.length} selected, ${name}: ${changed >= before.length ? "moves/changes all" : changed ? `changes ${changed} of ${before.length}` : "NOTHING changes"} | told: ${told || "nothing"}${fault ? ` | console: ${fault.slice(0, 220)}` : ""}`);
};
const selectAll = async s => { await s.page.keyboard.press("Meta+a"); for (let t = Date.now(); Date.now() - t < 30000 && await s.selected() < 10; ) await sleep(300); await sleep(4000); };
for (const size of (process.env.ONLY ?? "165,265,500").split(",").map(Number)) {
  let s;
  try {
    s = await opened(size);
    await selectAll(s);
    /* the arrow key */
    let before = await s.snap(); s.lines.length = 0;
    await s.page.keyboard.press("ArrowRight");
    await report(s, "one arrow nudge", before, await changedIn(s, before, "at"));
    /* the gumball with Dislocate on */
    await s.page.locator("#cad-play-shape").getByText("Utilities", { exact: true }).click(); await sleep(700);
    await s.page.locator("#cad-play-shape").getByText("Dislocate", { exact: true }).click(); await sleep(3000);
    if (await s.selected() < 10) await selectAll(s);
    const hit = () => s.page.evaluate(sel => document.querySelector(sel).getAttribute("data-gumball-handle-hit"), shape);
    let at = null;
    for (let y = 100; y <= 430 && !at; y += 8) for (let x = 20; x <= 690 && !at; x += 8) { await s.page.mouse.move(x, y); const kind = await hit(); if (kind && /move|translate|axis|plane/i.test(kind)) at = [x, y, kind]; }
    if (!at) console.log(`${(await s.snap()).length} selected, gumball drag: no handle found by the script (selected ${await s.selected()})`);
    else {
      before = await s.snap(); s.lines.length = 0;
      await s.page.mouse.move(at[0], at[1]); await s.page.mouse.down(); await s.page.mouse.move(at[0] + 45, at[1] + 20, { steps: 8 }); await sleep(300); await s.page.mouse.up();
      await report(s, `gumball drag (${at[2]})`, before, await changedIn(s, before, "at"));
    }
    if (size === 500) {
      await s.close(); s = await opened(size); await selectAll(s);
      const field = name => s.page.locator(`[id$="object.${name}"], [id$="object.${name}.input"]`).first();
      if (!await s.page.locator('[id$="color.input"]').count()) { await s.page.locator("[data-slot=panel-tab-button]").filter({ hasText: "Inspection" }).click(); await sleep(3000); }
      before = await s.snap(); s.lines.length = 0;
      await s.page.locator('[id$="color.input"]').first().evaluate(e => { Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(e, "#ff8800"); e.dispatchEvent(new Event("input", { bubbles: true })); e.dispatchEvent(new Event("change", { bubbles: true })); });
      await report(s, "colour in the panel", before, await changedIn(s, before, "color", 60000));
      before = await s.snap(); s.lines.length = 0;
      await field("layer.select").click(); await sleep(1500); await s.page.locator("[role=option]").nth(2).click(); await sleep(8000);
      const layers = await s.page.evaluate(() => [...document.querySelectorAll('[id$="object.layer.select"]')].map(e => e.innerText.trim()).join());
      const told = await s.page.evaluate(() => (window.__said ?? []).splice(0).join(" ; "));
      console.log(`${before.length} selected, layer in the panel: the panel now reads "${layers}" | told: ${told || "nothing"} | console: ${s.lines.find(l => /command|too|large|bytes|refus|fail|fault/i.test(l))?.slice(0, 220) ?? "-"}`);
    }
  } catch (error) {
    console.log(`${size}: NOT POSSIBLE: ${error.message.split("\n")[0].slice(0, 200)}`);
  }
  await s?.close().catch(() => {});
}
