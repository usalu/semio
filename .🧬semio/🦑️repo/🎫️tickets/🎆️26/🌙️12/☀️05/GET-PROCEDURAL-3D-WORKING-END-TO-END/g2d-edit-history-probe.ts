/** 🧭️ Witness Generation 2D Demo edit and history against an already-running playground. */
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { captureGeneration2dPreviewPaint } from "./g2d-preview-paint";
import { inspectSvgDownload } from "./g2d-svg-download";
import svgExport from "./svg-export-contract.json";

const checkSvg = process.argv.includes("--svg");

const origin = process.env.SEMIO_TEST_SERVICE_ORIGIN ?? "http://127.0.0.1:6025/";
const cases = [
  { language: "en", locale: "en-US", none: "No example", undo: "Undo", redo: "Redo" },
  { language: "de", locale: "de-DE", none: "Kein Beispiel", undo: "Rückgängig", redo: "Wiederholen" },
] as const;
type DownloadWindow = typeof globalThis & { generation2dDownloadMimeTypes?: Map<string, string> };
const downloadsPath = resolve(import.meta.dir, "🗑️generated", "g2d-browser-downloads");
if (checkSvg) await mkdir(downloadsPath, { recursive: true });
const browser = await launchBrowserV1(checkSvg ? { downloadsPath } : {});
let failures = 0;
try {
  for (const row of cases) {
    const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: row.locale });
    await context.addInitScript(captureGeneration2dPreviewPaint);
    if (checkSvg) await context.addInitScript(() => {
      const mimeTypes = new Map<string, string>();
      (globalThis as DownloadWindow).generation2dDownloadMimeTypes = mimeTypes;
      const createObjectURL = URL.createObjectURL.bind(URL);
      URL.createObjectURL = (source) => {
        const url = createObjectURL(source);
        if (source instanceof Blob) mimeTypes.set(url, source.type);
        return url;
      };
    });
    const page = await context.newPage();
    const diagnostics: { kind: string; text: string }[] = [];
    page.on("pageerror", error => diagnostics.push({ kind: "pageerror", text: error.message }));
    page.on("console", message => {
      const text = message.text();
      if (message.type() === "error" || /^input #\d+ .* refused: |actor-poll\.terminal|original-turn\.native-return-refused|undeclared refusal|DuplicateSiblingKey|OwnershipLimit/i.test(text))
        diagnostics.push({ kind: "console." + message.type(), text });
    });
    page.on("requestfailed", request => diagnostics.push({ kind: "requestfailed", text: request.url() + " " + (request.failure()?.errorText ?? "") }));
    page.on("response", response => { if (response.status() >= 400) diagnostics.push({ kind: "http", text: response.status() + " " + response.url() }); });
    try {
      await page.goto(origin, { waitUntil: "domcontentloaded", timeout: 120000 });
      const picker = page.locator('[id="playground.navbar.fixture"]');
      await picker.waitFor({ timeout: 120000 });
      const skip = page.locator('[id="ui.introduction.skip"]');
      if (await skip.isVisible()) await skip.click();
      const documentLanguage = await page.locator("html").getAttribute("lang");
      if (!documentLanguage?.toLowerCase().startsWith(row.language)) throw new Error("Expected locale " + row.language + ", got " + documentLanguage);
      await picker.click();
      await page.getByRole("option", { name: row.none, exact: true }).click();
      await picker.getByText(row.none, { exact: true }).waitFor({ timeout: 30000 });
      await picker.click();
      await page.getByRole("option", { name: "Demo", exact: true }).click();
      await picker.getByText("Demo", { exact: true }).waitFor({ timeout: 30000 });
      const slider = page.getByRole("slider", { name: "Width", exact: true });
      type Paint = { sequence: number; points: readonly (readonly [number, number])[]; transform: readonly number[] };
      type PaintedWindow = typeof globalThis & { generation2dPreviewPaints?: Paint[] };
      let priorPaint = 0;
      const readPaint = async (width: number) => {
        const result = await page.waitForFunction(({ priorPaint, width }) => {
          const sample = (globalThis as PaintedWindow).generation2dPreviewPaints?.at(-1);
          const corners = [[0, 0], [width, 0], [width, 10], [0, 10]];
          return sample && sample.sequence > priorPaint
            && sample.points.every(([x, y], i) => x === corners[i]?.[0] && y === corners[i]?.[1]) ? sample : null;
        }, { priorPaint, width }, { timeout: 90000, polling: 150 });
        const paint = await result.jsonValue();
        await result.dispose();
        if (!paint) throw new Error("Expected freshly painted rectangle");
        priorPaint = paint.sequence;
        console.log(JSON.stringify({ language: row.language, event: "drawing", width, ...paint }));
      };
      const readValue = async (value: string) => {
        const deadline = Date.now() + 90000;
        let observed: string | null = null;
        while (Date.now() < deadline) {
          if (await slider.isVisible()) {
            observed = await slider.evaluate(element => element.getAttribute("aria-valuenow") ?? (element as HTMLInputElement).value);
            if (observed === value) {
              console.log(JSON.stringify({ language: row.language, event: "width", value }));
              return;
            }
          }
          await page.waitForTimeout(100);
        }
        throw new Error("Expected Width " + value + ", observed " + observed);
      };
      const readSvg = async (state: string) => {
        if (!checkSvg) return;
        const expected = svgExport.history.find(sample => sample.state === state);
        if (!expected) throw new Error("Missing SVG fixture state " + state);
        const command = page.locator('[id^="command."][id$=".exportMediaFile"]:not([id^="command.category."]):visible')
          .filter({ has: page.getByText(svgExport.port.labels[row.language], { exact: true }) });
        if (!await command.isVisible()) {
          const tabs = page.locator('[id^="command.category."]:not([id$=".form"]):not([id$=".list"]):visible');
          if (await tabs.count() === 0) await page.locator('[id="framework.category.command"]').click();
          await tabs.first().waitFor({ timeout: 30000 });
          for (const tab of await tabs.all()) {
            if (await command.isVisible()) break;
            await tab.click();
          }
        }
        const [download] = await Promise.all([
          page.waitForEvent("download", { timeout: 90000 }),
          command.click({ timeout: 30000 }),
        ]);
        if (download.suggestedFilename() !== svgExport.port.filename) throw new Error("Unexpected SVG filename " + download.suggestedFilename());
        const mime = await page.evaluate(url => (globalThis as DownloadWindow).generation2dDownloadMimeTypes?.get(url), download.url());
        if (mime !== svgExport.port.mime) throw new Error("Unexpected SVG MIME type " + mime);
        const path = await download.path();
        if (!path) throw new Error("Missing downloaded SVG");
        const contents = await Bun.file(path).text();
        const drawing = await page.evaluate(inspectSvgDownload, { contents, expected });
        console.log(JSON.stringify({ language: row.language, event: "svg-download", state, filename: download.suggestedFilename(), mime, ...drawing }));
      };
      await readValue("30");
      const canvas = page.locator('[data-surface-id="generation2d.play.preview"] canvas');
      await canvas.first().waitFor({ state: "visible", timeout: 30000 });
      console.log(JSON.stringify({ language: row.language, event: "preview", count: await canvas.count(), visible: true }));
      await readPaint(30);
      await readSvg("initial");
      await slider.press("ArrowRight");
      await readValue("31");
      await readPaint(31);
      await readSvg("edit");
      const history = page.locator('[id="framework.panel.history"]');
      if (await history.getAttribute("aria-pressed") !== "true") await history.click();
      await page.getByRole("button", { name: row.undo, exact: true }).click({ timeout: 30000 });
      await readValue("30");
      await readPaint(30);
      await readSvg("undo");
      await page.getByRole("button", { name: row.redo, exact: true }).click({ timeout: 30000 });
      await readValue("31");
      await readPaint(31);
      await readSvg("redo");
      await page.waitForTimeout(1000);
      if (diagnostics.length > 0) throw new Error("Browser reported an error; see diagnostics");
      console.log(JSON.stringify({ language: row.language, event: "passed", values: [30, 31, 30, 31] }));
    } catch (error) {
      failures++;
      console.error(JSON.stringify({ language: row.language, event: "failed", error: String(error) }));
    } finally {
      console.log(JSON.stringify({ language: row.language, event: "diagnostics", entries: diagnostics }));
      await context.close();
    }
  }
} finally {
  await browser.close();
}
if (failures) process.exitCode = 1;
