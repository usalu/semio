/** 🔤️ Imports an authored Generation2D archive and observes actual preview canvas text. */
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { captureGeneration2dTextPaint } from "./g2d-text-observer";

const origin = process.env.SEMIO_TEST_SERVICE_ORIGIN ?? "http://127.0.0.1:6025/";
const filename = "g2d-authored-text.semio-archive";
const archive = await readFile(resolve(import.meta.dir, "🗑️generated", filename));
if (archive.length === 0) throw new Error("Text archive fixture is empty");
const browser = await launchBrowserV1();
const diagnostics: string[] = [];
try {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-US" });
  await context.addInitScript(captureGeneration2dTextPaint);
  const page = await context.newPage();
  page.on("pageerror", error => diagnostics.push("pageerror: " + error.message));
  page.on("console", message => { const text = message.text(); if (message.type() === "error" || /actor-poll\.terminal|original-turn\.native-return-refused|undeclared refusal|OwnershipLimit/i.test(text)) diagnostics.push("console: " + text); });
  page.on("requestfailed", request => diagnostics.push("requestfailed: " + request.url() + " " + (request.failure()?.errorText ?? "")));
  page.on("response", response => { if (response.status() >= 400) diagnostics.push("http: " + response.status() + " " + response.url()); });
  try {
    await page.goto(origin, { waitUntil: "domcontentloaded", timeout: 120000 });
    const beacon = await page.waitForFunction(() => { const data = document.documentElement.dataset; return data.semioOsReady !== undefined ? "ready" : data.semioOsError !== undefined ? "error:" + data.semioOsError : data.semioOsNotFound !== undefined ? "not-found:" + data.semioOsNotFound : null; }, undefined, { timeout: 120000 });
    const status = await beacon.jsonValue(); await beacon.dispose();
    if (status !== "ready") throw new Error("Playground boot " + status);
    const intro = page.locator('[data-slot="introduction-veil"]');
    if (await intro.count()) {
      const skip = intro.getByRole("button", { name: /skip|überspringen/i }).first();
      await skip.waitFor({ state: "visible", timeout: 30000 });
      await skip.click();
      await intro.waitFor({ state: "hidden", timeout: 30000 });
    }
    if (!(await page.locator("html").getAttribute("lang"))?.toLowerCase().startsWith("en")) throw new Error("Expected English shell locale");
    await page.locator('[id="playground.navbar.fixture"]').waitFor({ timeout: 120000 });
    const before = await page.evaluate(() => (globalThis as typeof globalThis & { generation2dTextPaintSequence: number }).generation2dTextPaintSequence);
    await page.keyboard.press("Escape");
    await page.evaluate(() => { if (document.activeElement instanceof HTMLElement) document.activeElement.blur(); document.body.focus(); });
    await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
    const input = page.locator('[role="dialog"] [data-slot="command-input"]').first();
    await input.waitFor({ state: "visible", timeout: 30000 });
    await input.fill("Import Document…");
    const option = page.locator('[data-command-item-id$="editor.importArtifactDocument"]').first();
    await option.waitFor({ state: "visible", timeout: 30000 });
    let selected = false;
    for (let i = 0; i < 12; i++) {
      const active = page.locator('[role="option"][aria-selected="true"]').first();
      if ((await active.getAttribute("data-command-item-id").catch(() => null))?.endsWith("editor.importArtifactDocument")) { selected = true; break; }
      await page.keyboard.press("ArrowDown");
    }
    if (!selected) throw new Error("Exact Import Document command was not selected");
    const opened = page.getByText('Opened “' + filename + '” as a new document.', { exact: true }).waitFor({ state: "visible", timeout: 120000 });
    void opened.catch(() => {});
    const chooser = page.waitForEvent("filechooser", { timeout: 30000 });
    void chooser.catch(() => {});
    await page.keyboard.press("Enter");
    await (await chooser).setFiles({ name: filename, mimeType: "application/vnd.semio.document-archive", buffer: archive });
    await opened;
    const result = await page.waitForFunction(({ before }) => {
      type Paint = { sequence: number; token: number; text: string; x: number; y: number; font: string; baseline: string; surface: string; panelId: string; tabId: string; windowId: string; transform: number[] };
      const paints = (globalThis as typeof globalThis & { generation2dTextPaints?: Paint[] }).generation2dTextPaints ?? [];
      const first = paints.findLast(p => p.sequence > before && p.text === "Grüße 東京 🐈" && p.x === 10 && p.y === 20 && p.font.includes("Noto Emoji") && p.font.includes("14px") && p.baseline === "alphabetic");
      if (!first) return null;
      const second = paints.findLast(p => p.sequence > first.sequence && p.token === first.token && p.windowId === first.windowId && p.text === "A&B" && p.x === 10 && p.y > 20 && p.font === first.font && p.transform.every((v, i) => v === first.transform[i]));
      const panel = document.getElementById(first.panelId), tab = document.getElementById(first.tabId);
      const surface = panel?.querySelector('[data-surface-id="generation2d.play.preview"]');
      const tokens = (globalThis as typeof globalThis & { generation2dTextSurfaceTokens: WeakMap<Element, number> }).generation2dTextSurfaceTokens;
      if (!second || !panel || !tab || panel.getAttribute("aria-labelledby") !== first.tabId || tab.getAttribute("aria-selected") !== "true" || tab.closest('[data-window-id]')?.getAttribute("data-window-id") !== first.windowId || !panel.getClientRects().length || !surface?.querySelector("canvas") || tokens.get(surface) !== first.token || !first.transform.every(Number.isFinite) || first.transform[0]! * first.transform[3]! - first.transform[1]! * first.transform[2]! === 0) return null;
      return { first, second };
    }, { before }, { timeout: 120000, polling: 150 });
    console.log(JSON.stringify({ event: "imported-text-paint", paint: await result.jsonValue(), transportBinding: "not observed" }));
    await result.dispose();
    if (diagnostics.length) throw new Error("Browser diagnostics: " + JSON.stringify(diagnostics));
  } finally { if (diagnostics.length) console.error(JSON.stringify({ event: "browser-diagnostics", diagnostics })); await context.close(); }
} finally { await browser.close(); }
