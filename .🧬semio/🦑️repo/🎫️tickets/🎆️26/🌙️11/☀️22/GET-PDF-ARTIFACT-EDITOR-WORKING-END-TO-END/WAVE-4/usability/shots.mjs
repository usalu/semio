// 📸️ First-sight probe of the served PDF site: node shots.mjs <before|after> (PDF_PANE_URL, default http://127.0.0.1:6262/).
// Waits for the machine's one browser slot, then boots each viewport in English and German, records covered controls,
// cut labels and the header, and (after) tries Ctrl/Cmd+O, a window drop, a pinch and Ctrl/Cmd+S.
import { execSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url)), root = resolve(here, "../../../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH = join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = await import("playwright");
const phase = process.argv[2] ?? "before", url = process.env.PDF_PANE_URL ?? "http://127.0.0.1:6262/";
const out = join(here, "../../🗑️generated/usability", phase);
mkdirSync(out, { recursive: true });
const fixture = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
const only = process.env.SHOTS_ONLY?.split(",");
const viewports = [["desktop", 1440, 900], ["small", 1024, 768], ["tablet", 820, 1180], ["phone", 390, 844]];

const free = () => Number(/free percentage: (\d+)/u.exec(execSync("memory_pressure").toString())?.[1] ?? 100);
const slots = join(here, "../../🗑️generated/browser-slots");
mkdirSync(slots, { recursive: true });
let slot = null;
for (let waited = 0; slot === null; waited += 5) {
  if (free() > 50) for (const n of (process.env.PDF_BROWSER_SLOTS ?? "5").split(" ")) {
    try { mkdirSync(join(slots, n)); slot = join(slots, n); writeFileSync(join(slot, "pid"), String(process.pid)); break; } catch {}
  }
  if (slot !== null) break;
  if (waited >= 3600) throw new Error("no free browser slot within an hour; run again later");
  await new Promise(done => setTimeout(done, 5000));
}
process.on("exit", () => { try { rmSync(slot, { recursive: true }); } catch {} });

const measure = () => {
  const controls = [...document.querySelectorAll("button, input, select, [role=tab], [role=treeitem] input")].filter(element => element.getClientRects().length > 0);
  const covered = controls.flatMap(element => {
    const box = element.getBoundingClientRect(), x = box.left + box.width / 2, y = box.top + box.height / 2;
    if (box.width === 0 || x < 0 || y < 0 || x > innerWidth || y > innerHeight) return [];
    const top = document.elementFromPoint(x, y);
    return !top || element === top || element.contains(top) || top.contains(element) ? [] : [{ control: (element.textContent || element.id || element.tagName).trim().slice(0, 40), by: (top.textContent || top.className || top.tagName).toString().trim().slice(0, 40) }];
  });
  const cut = [...document.querySelectorAll('[data-slot="tree-label"]')].filter(element => element.scrollWidth > element.clientWidth + 1).map(element => element.textContent);
  return { title: document.title, header: document.querySelector('[data-slot="app-name"]')?.textContent, actions: !!document.querySelector("[data-semio-document-actions]"), empty: document.querySelector("[data-semio-empty-document]")?.textContent ?? null, covered: covered.slice(0, 25), cut, footer: document.querySelector("footer")?.innerText };
};

let report = [];
try { report = JSON.parse(readFileSync(join(out, "report.json"), "utf8")); } catch {}
{
  for (const locale of ["en-US", "de-DE"]) for (const [name, width, height] of viewports) {
    if (only && !only.includes(`${name}-${locale.slice(0, 2)}`)) continue;
    const touch = name === "phone" || name === "tablet";
    const tag = `${name}-${locale.slice(0, 2)}`;
    for (let go = 0; go < 3; go += 1) {
    let browser = null;
    for (let waited = 0; free() <= 50 && waited < 900; waited += 5) await new Promise(done => setTimeout(done, 5000));
    try {
    browser = await chromium.launch();
    const context = await browser.newContext({ locale, viewport: { width, height }, hasTouch: touch, isMobile: touch, acceptDownloads: true });
    const page = await context.newPage(), faults = [];
    page.on("pageerror", error => faults.push(String(error).slice(0, 200)));
    await page.goto(url);
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady !== undefined, null, { timeout: 240_000 });
    await page.keyboard.press("Escape");
    await page.waitForTimeout(6000);
    await page.screenshot({ path: join(out, `${tag}-1-start.png`) });
    const row = { tag, start: await page.evaluate(measure), faults };
    if (phase === "after") {
      const german = locale === "de-DE";
      const history = () => page.evaluate(() => JSON.parse(document.querySelector("[data-history-json]")?.getAttribute("data-history-json") ?? "{}").entries ?? null);
      const shot = async name => { await page.screenshot({ path: join(out, `${tag}-${name}.png`) }); };
      const chooserOf = async action => { const chooser = page.waitForEvent("filechooser", { timeout: 8000 }).catch(() => null); await action(); return chooser; };
      const attempt = async (label, action) => { try { row[label] = await action(); } catch (error) { row[label] = `FAILED ${String(error).split("\n")[0].slice(0, 160)}`; } };
      await attempt("emptyButton", async () => (await chooserOf(() => page.locator('[id="framework.document.empty.open"]').click({ timeout: 5000 }))) !== null);
      await attempt("openButton", async () => (await chooserOf(() => page.locator('[id="framework.document.open"]').first().click({ timeout: 5000 }))) !== null);
      await attempt("modO", async () => (await chooserOf(() => page.keyboard.press("ControlOrMeta+o"))) !== null);
      await attempt("opened", async () => {
        if (name === "small") {
          const data = await page.evaluateHandle(bytes => { const transfer = new DataTransfer(); transfer.items.add(new File([new Uint8Array(bytes)], "two-pages.pdf", { type: "application/pdf" })); return transfer; }, [...readFileSync(fixture)]);
          for (const type of ["dragover", "drop"]) await page.dispatchEvent("body", type, { dataTransfer: data });
        } else (await chooserOf(() => page.locator('[id="framework.document.open"]').first().click({ timeout: 5000 }))).setFiles(fixture);
        await page.waitForTimeout(9000);
        await shot("2-opened");
        return page.evaluate(measure);
      });
      if (touch) await attempt("pinch", async () => {
        const session = await context.newCDPSession(page);
        await session.send("Input.synthesizePinchGesture", { x: width / 2, y: height * 0.6, scaleFactor: 2, gestureSourceType: "touch" });
        await page.waitForTimeout(3000);
        await shot("3-pinched");
        return page.evaluate(() => visualViewport.scale);
      });
      await attempt("draw", async () => {
        const before = await history();
        const tab = async title => { if (name === "phone") await page.getByRole("tab", { name: title, exact: true }).first().click({ timeout: 5000 }); };
        await tab(german ? "Navigieren und Suchen" : "Navigate and find");
        await page.getByRole("button", { name: german ? "Freihand zeichnen" : "Draw freehand" }).or(page.getByText(german ? "Freihand zeichnen" : "Draw freehand", { exact: true })).first().click({ timeout: 5000 });
        await page.waitForTimeout(1500);
        await tab(german ? "Seite" : "Page");
        await page.waitForTimeout(1000);
        const paper = await page.locator(".semio-canvas-2d-host canvas").first().boundingBox();
        await page.mouse.move(paper.x + paper.width * 0.45, paper.y + paper.height * 0.4);
        await page.mouse.down();
        for (let step = 1; step <= 12; step += 1) await page.mouse.move(paper.x + paper.width * (0.45 + step * 0.01), paper.y + paper.height * (0.4 + Math.sin(step) * 0.05), { steps: 2 });
        await page.mouse.up();
        await page.waitForTimeout(4000);
        await shot("4-drawn");
        if (touch) {
          const zoom = await context.newCDPSession(page);
          await zoom.send("Input.synthesizePinchGesture", { x: paper.x + paper.width / 2, y: paper.y + paper.height * 0.4, scaleFactor: 2, gestureSourceType: "touch" });
          await page.waitForTimeout(3000);
          await shot("4b-pinched-drawing");
        }
        return { before, after: await history() };
      });
      await attempt("newAsks", async () => {
        await page.locator('[id="framework.document.new"]').first().click({ timeout: 5000 });
        await page.waitForTimeout(1000);
        const asks = await page.locator("[data-semio-new-question]").count() === 1;
        await shot("5-new-question");
        if (asks) await page.locator('[id="framework.document.new.keep"]').click();
        return asks;
      });
      await attempt("saved", async () => {
        const download = page.waitForEvent("download", { timeout: 30_000 }).catch(() => null);
        await page.keyboard.press("ControlOrMeta+s");
        const file = await download;
        await page.waitForTimeout(3000);
        return file === null ? null : { name: file.suggestedFilename(), head: readFileSync(await file.path()).subarray(0, 8).toString() };
      });
      await attempt("menu", async () => {
        if (name === "phone") await page.locator('[id="ui.mobilePanel.toggle"]').click({ timeout: 5000 });
        else await page.getByRole("tab", { name: german ? "Dokument" : "Artifact" }).or(page.getByText(german ? "Dokument" : "Artifact", { exact: true })).first().click({ timeout: 5000 });
        await page.waitForTimeout(1500);
        await shot("6-menu");
        await page.keyboard.press("Escape");
        return true;
      });
      await attempt("newAfterSave", async () => {
        await page.locator('[id="framework.document.new"]').first().click({ timeout: 5000 });
        await page.waitForTimeout(7000);
        await shot("7-new");
        return page.evaluate(measure);
      });
    }
    report = [...report.filter(entry => entry.tag !== tag), row];
    writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 1));
    console.log(tag, JSON.stringify(row).slice(0, 900));
    await context.close();
    if (JSON.stringify(row).includes("has been closed")) continue;
    break;
    } catch (error) { console.log(tag, "FAILED", String(error).split("\n")[0].slice(0, 200)); } finally { await browser?.close().catch(() => {}); }
    }
  }
}
