/** 🔁️ Edit after edit on many selected objects of a 500-object document: does each one land, how long does it take, and at which count does something stall or trap.
 * The selection is made by locking the other objects in the imported file. usage: repeat-edit-run.mjs <url>   SERIES=200:layer*20,colour*10,move*10 PAUSE=0 */
import { readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { anchorDrawing } from "./drawn-points.mjs";

const url = process.argv[2], sleep = ms => new Promise(r => setTimeout(r, ms)), pause = Number(process.env.PAUSE ?? 0);
const shape = "#cad-play-shape .semio-world-3d-host", flags = ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"];
const full = JSON.parse(readFileSync(new URL("./full-copy-500.json", import.meta.url), "utf8"));
/** the two imports that make 500 objects out of the house's 15; all but `open` of them are locked */
function parts(open) {
  return [[0, 250], [250, 485]].map(([from, to]) => {
    const part = structuredClone(full), held = part.models.find(m => m.id === "spatial.shape").semioModel;
    held.elements = held.elements.slice(from, to).map((element, i) => { const lock = element.psets[0].properties.find(p => p.key === "locked"); lock.value.value = from + i >= open; return element; });
    return part;
  });
}
for (const series of (process.env.SERIES ?? "200:layer*20,colour*10,move*10").split(";")) {
  const [want, plan] = series.split(":"), edits = plan.split(",").flatMap(step => { const [kind, times] = step.split("*"); return Array(Number(times)).fill(kind); });
  const dir = `${tmpdir()}/repeat-edit-${new URL(url).port}`;
  rmSync(dir, { recursive: true, force: true });
  const context = await chromium.launchPersistentContext(dir, { channel: "chrome", headless: true, viewport: { width: 1400, height: 900 }, args: flags });
  const times = [];
  let done = 0, said = "";
  try {
    const page = anchorDrawing(await context.newPage()), lines = [];
    page.on("console", m => { if (["error", "warning"].includes(m.type())) lines.push(m.text().replace(/\s+/g, " ").slice(0, 400)); });
    const snap = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").map(i => ({ id: i.id, at: i.position.map(v => Math.round(v * 100) / 100).join(), color: i.color })), shape).catch(() => []);
    const selected = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.selectionJson ?? "{}").selectedIds?.length ?? 0, shape).catch(() => 0);
    await page.goto(url); await page.waitForSelector(`${shape}[data-instances-json]`, { timeout: 200000 }); await sleep(6000);
    await page.mouse.click(680, 250); await sleep(500);
    await page.getByText("New document", { exact: true }).click(); await sleep(7000); await page.mouse.click(680, 250); await sleep(500);
    let held = 15;
    for (const part of parts(Number(want) - 15)) {
      await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click(); await page.locator("#cad-play-shape").getByPlaceholder("Search entries").fill("port"); await sleep(600);
      const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("button", { name: "Import CAD File" }).click()]);
      await chooser.setFiles({ name: "part.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(part)) });
      held += part.models.find(m => m.id === "spatial.shape").semioModel.elements.length;
      for (let t = Date.now(); Date.now() - t < 180000 && (await snap()).length < held; ) await sleep(500);
      await sleep(5000); await page.keyboard.press("Escape"); await page.mouse.click(680, 250); await sleep(600);
    }
    const objects = (await snap()).length;
    await page.keyboard.press("Meta+a"); for (let t = Date.now(); Date.now() - t < 40000 && await selected() < 10; ) await sleep(300); await sleep(5000);
    const picked = await selected();
    if (!await page.locator('[id$="color.input"]').count()) { await page.locator("[data-slot=panel-tab-button]").filter({ hasText: "Inspection" }).click(); await sleep(4000); }
    const layer = () => page.locator('[id$="object.layer.select"], [id$="object.layer"] [role=combobox]').first();
    const layerName = () => layer().innerText().then(t => t.trim(), () => "");
    const faulted = () => lines.find(l => /actor-trapped|worker fault|InvariantViolated|capacity|retained command|refus|fail/i.test(l));
    console.log(`${objects} objects, ${picked} selected (wanted ${want}), ${edits.length} edits${pause ? `, ${pause} s pause` : ""}`);
    let nth = 0;
    for (const kind of edits) {
      lines.length = 0;
      const before = await snap(), was = await layerName(), from = Date.now();
      let landed = async () => false;
      if (kind === "layer") {
        await layer().click(); await page.locator("[role=option]").first().waitFor({ timeout: 20000 });
        const options = page.locator("[role=option]"), texts = (await options.allInnerTexts()).map(t => t.trim()), target = [1, 2].map(i => texts[i]).find(t => t !== was);
        await options.filter({ hasText: target }).first().click();
        landed = async () => (await layerName()) === target;
      } else if (kind === "colour") {
        await page.locator('[id$="color.input"]').first().evaluate((e, value) => { Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(e, value); e.dispatchEvent(new Event("input", { bubbles: true })); e.dispatchEvent(new Event("change", { bubbles: true })); }, ["#ff8800", "#0088ff"][nth % 2]);
        landed = async () => (await snap()).filter((o, i) => o.color !== before[i]?.color).length >= picked;
      } else {
        await page.keyboard.press(nth % 2 ? "ArrowLeft" : "ArrowRight");
        landed = async () => (await snap()).filter((o, i) => o.at !== before[i]?.at).length >= picked;
      }
      let ok = false;
      while (!ok && Date.now() - from < 60000 && !faulted()) { await sleep(250); ok = await landed(); }
      nth++;
      const took = (Date.now() - from) / 1000;
      if (!ok) { said = await page.evaluate(() => [...new Set([...document.querySelectorAll("[role=alert],[role=status]")].map(e => e.innerText.replace(/\s+/g, " ").trim()).filter(t => t && !/^(Saved in this browser\.|local only)$/.test(t)))].join(" ; ").slice(0, 250)); said = `edit ${nth} (${kind}) did not land after ${took.toFixed(0)} s | told: ${said || "nothing"} | console: ${faulted()?.slice(0, 300) ?? "-"}`; break; }
      done++; times.push([kind, took]);
      await sleep(1000 + pause * 1000);
    }
  } catch (error) {
    said = `script stopped at edit ${done + 1}: ${error.message.split("\n")[0].slice(0, 200)}`;
  }
  const by = kind => { const t = times.filter(x => x[0] === kind).map(x => x[1]); return t.length ? `${kind} ${t.length}× ${Math.min(...t).toFixed(1)}–${Math.max(...t).toFixed(1)} s` : ""; };
  console.log(`SERIES ${series}${pause ? ` pause ${pause}` : ""}: ${done}/${edits.length} landed; ${["layer", "colour", "move"].map(by).filter(Boolean).join(", ")}${said ? ` | ${said}` : ""}`);
  await context.close().catch(() => {});
  rmSync(dir, { recursive: true, force: true });
}
