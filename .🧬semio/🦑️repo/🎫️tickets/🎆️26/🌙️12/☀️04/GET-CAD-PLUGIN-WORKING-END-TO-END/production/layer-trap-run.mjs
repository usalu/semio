/** 🧱️ A panel change over many selected objects: whole console around a trap, the size from which it happens, and what is there after a reload.
 * usage: layer-trap-run.mjs <url>   SIZES=500,300; EDITS=layer,name,material,hidden,locked,colour,artifact */
import { execFileSync } from "node:child_process";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { anchorDrawing } from "./drawn-points.mjs";

const url = process.argv[2], server = new URL(url).host, sleep = ms => new Promise(r => setTimeout(r, ms));
const shape = "#cad-play-shape .semio-world-3d-host", flags = ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"];
const full = JSON.parse(readFileSync(new URL("./full-copy-500.json", import.meta.url), "utf8"));
async function opened(size) {
  const dir = `${tmpdir()}/layer-trap-${new URL(url).port}`, long = size === 500, address = long ? "http://127.0.0.1:8793/" : url;
  rmSync(dir, { recursive: true, force: true });
  if (long) {
    execFileSync("cp", ["-cR", `${process.env.HOME}/.sbc/saved-sessions/edits500-fails`, dir]);
    for (const gone of ["Default/Cache", "Default/Code Cache", "SingletonLock", "SingletonCookie", "SingletonSocket"]) rmSync(`${dir}/${gone}`, { recursive: true, force: true });
  }
  const context = await chromium.launchPersistentContext(dir, { channel: "chrome", headless: true, viewport: { width: 1400, height: 900 }, args: [...flags, ...(long ? [`--host-resolver-rules=MAP 127.0.0.1:8793 ${server}`] : [])] });
  const page = anchorDrawing(await context.newPage()), lines = [];
  page.on("console", m => lines.push(`${m.type()} ${m.text().replace(/\s+/g, " ").slice(0, 1200)}`));
  const snap = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").map(i => ({ id: i.id, color: i.color, disabled: i.disabled, label: i.label })), shape).catch(() => []);
  const selected = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.selectionJson ?? "{}").selectedIds?.length ?? 0, shape).catch(() => 0);
  const load = async least => { for (let t = Date.now(); Date.now() - t < 240000 && (await snap()).length < least; ) await sleep(500); await sleep(5000); await page.mouse.click(680, 250); await sleep(600); };
  await page.goto(address);
  await load(long ? 500 : 15);
  if (!long) {
    await page.getByText("New document", { exact: true }).click(); await sleep(7000); await page.mouse.click(680, 250); await sleep(500);
    const part = structuredClone(full); const held = part.models.find(m => m.id === "spatial.shape").semioModel; held.elements = held.elements.slice(0, size - 15);
    await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click(); await page.locator("#cad-play-shape").getByPlaceholder("Search entries").fill("port"); await sleep(600);
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("button", { name: "Import CAD File" }).click()]);
    await chooser.setFiles({ name: "part.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(part)) });
    for (let t = Date.now(); Date.now() - t < 120000 && (await snap()).length < size; ) await sleep(500);
    await sleep(6000); await page.keyboard.press("Escape"); await page.mouse.click(680, 250); await sleep(500);
  }
  return { dir, context, page, lines, snap, selected, load, async close() { await context.close(); rmSync(dir, { recursive: true, force: true }); } };
}
const selectAll = async s => { await s.page.keyboard.press("Meta+a"); for (let t = Date.now(); Date.now() - t < 40000 && await s.selected() < 10; ) await sleep(300); await sleep(4000); };
const inspector = async s => { if (!await s.page.locator('[id$="color.input"]').count()) { await s.page.locator("[data-slot=panel-tab-button]").filter({ hasText: "Inspection" }).click(); await sleep(3000); } };
const set = (locator, value) => locator.evaluate((e, value) => { Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(e, value); e.dispatchEvent(new Event("input", { bubbles: true })); e.dispatchEvent(new Event("change", { bubbles: true })); }, value);
const pick = async (s, name) => { await s.page.locator(`[id$="object.${name}.select"], [id$="object.${name}"] [role=combobox]`).first().click(); await sleep(1500); const options = s.page.locator("[role=option]"); const texts = await options.allInnerTexts(); await options.nth(Math.min(2, texts.length - 1)).click(); };
const EDITS = {
  layer: async s => { await inspector(s); await pick(s, "layer"); },
  material: async s => { await inspector(s); await pick(s, "material"); },
  colour: async s => { await inspector(s); await set(s.page.locator('[id$="color.input"]').first(), "#ff8800"); },
  name: async s => { await inspector(s); const field = s.page.locator('input[id$="label.input"], [id$="object.label"] input').first(); await field.fill("Renamed"); await field.press("Enter"); },
  hidden: async s => { await inspector(s); await s.page.locator('[id$="hidden.toggle"]').first().click(); },
  locked: async s => { await inspector(s); await s.page.locator('[id$="locked.toggle"]').first().click(); },
  artifact: async s => { await s.page.locator("[data-slot=panel-tab-button]").filter({ hasText: "Artifact" }).first().click(); await sleep(3000); await s.page.getByRole("button", { name: /Move selection here/ }).nth(1).click(); },
};
for (const size of (process.env.SIZES ?? "500").split(",").map(Number)) for (const edit of (process.env.EDITS ?? "layer").split(",")) {
  let s;
  try {
    s = await opened(size);
    await selectAll(s);
    const before = await s.snap(), picked = await s.selected(); s.lines.length = 0;
    await EDITS[edit](s);
    await sleep(Number(process.env.WAIT ?? 25000));
    const trapped = s.lines.find(l => /actor-trapped|worker fault/.test(l));
    const refused = s.lines.find(l => /retained command factory rejects|too large|refus/i.test(l));
    console.log(`${picked} selected, ${edit}: ${trapped ? "TRAPS" : refused ? "REFUSED" : "no trap"}${edit === "layer" ? ` | the panel reads layer "${await s.page.locator('[id$="object.layer"]').first().innerText().catch(() => "?")}"` : ""}`);
    if (trapped || refused) {
      const file = new URL(`./layer-trap-${picked}-${edit}.txt`, import.meta.url);
      writeFileSync(file, s.lines.join("\n") + "\n");
      for (const line of s.lines.filter(l => /trap|fault|demand|grant|refus|reject|InvalidValue|stalled|receipt/i.test(l)).slice(0, 4)) console.log(`   ${line.slice(0, 700)}`);
    }
    if (trapped && process.env.AFTER) {
      await sleep(8000); await s.load(before.length > 400 ? 500 : 15);
      const after = await s.snap();
      const lost = before.filter(o => !after.some(a => a.id === o.id)).length, recoloured = after.filter((o, i) => o.color !== before[i]?.color).length;
      console.log(`   after the restart/reload: ${after.length} of ${before.length} objects, ${lost} lost, ${recoloured} with another colour`);
      await selectAll(s); await inspector(s);
      console.log(`   the panel now reads for the selection: layer "${await s.page.locator('[id$="object.layer"]').first().innerText().catch(() => "?")}"`);
      const n = (await s.snap()).length; await s.page.mouse.click(680, 250); await sleep(500); await s.page.keyboard.press("Meta+z"); await sleep(12000);
      await selectAll(s);
      console.log(`   undo after it: ${(await s.snap()).length} objects (was ${n}), layer "${await s.page.locator('[id$="object.layer"]').first().innerText().catch(() => "?")}"`);
    }
  } catch (error) {
    console.log(`${size} ${edit}: NOT POSSIBLE: ${error.message.split("\n")[0].slice(0, 200)} | ${s?.lines.find(l => /actor-trapped|worker fault/.test(l))?.slice(0, 200) ?? ""}`);
  }
  await s?.close().catch(() => {});
}
