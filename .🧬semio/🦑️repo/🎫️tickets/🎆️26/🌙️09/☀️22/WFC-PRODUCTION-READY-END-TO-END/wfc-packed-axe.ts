/** ♿️ Audits real packed WFC pages with the local Pages adapter and axe-core. */
import { packedLabelsV1 } from "./wfc-packed-label.ts";
import { packedReceiptDigestV1, servePackedSiteV1 } from "./wfc-packed-receipt.ts";
import { assertPackedExampleV1 } from "./wfc-packed-example.ts";
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { writeAxeReportV1, type AxeReportV1 } from "./wfc-axe-report.ts";
import { join, resolve } from "node:path";
import type { Page } from "playwright";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import { browserContextTouchV1, isPackedBrowserV1 } from "./wfc-browser-options.ts";
import axe from "axe-core";
import { SITE_MANIFEST } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json" with { type: "json" };
import cases from "./wfc-browser-cases.json" with { type: "json" };

const [folder, name = "chromium"] = process.argv.slice(2);
assert.ok(folder, "Pass the published packed WFC directory");
assert.ok(isPackedBrowserV1(name), "Expected chromium, webkit or firefox");
const root = resolve(folder), workspace = resolve(import.meta.dir, "../../../../../../..");
const manifestPath = join(root, SITE_MANIFEST);
const receipt = await readFile(manifestPath);
const publicationManifestSha256 = packedReceiptDigestV1(receipt);
const manifest = JSON.parse(receipt.toString("utf8")) as { version: number; files: { path: string }[] };
assert.equal(manifest.version, 1, "Expected the publication manifest");
const files = new Set(manifest.files.map(row => row.path));
assert.ok(files.has("index.html") && site.editors.every(editor => files.has(editor.variant + "/index.html")), "Published landing and editor routes required");
const timeout = cases.timeoutMs, auditTimeout = 45000;
const reports: unknown[] = [];
const report: AxeReportV1 = { browser: name, publicationManifestSha256, scope: "automated WCAG tags; incomplete checks need review", status: "running", reports, errors: [] };
const output = join(import.meta.dir, "🗑️generated", "wfc-axe", name + "-" + publicationManifestSha256.slice(0, 12) + ".json");
const checkpoint = () => writeAxeReportV1(output, report);
let failed = false;
let browser: import("playwright").Browser | undefined;
let hosted: Awaited<ReturnType<typeof servePackedSiteV1>> | undefined;
let descriptor: unknown;

async function ready(page: Page, editor: typeof site.editors[number], locale: "en" | "de", mobile: boolean) {
  await page.waitForFunction(() => document.querySelector("[data-shell-ready], [data-shell-error], [data-shell-not-found]"), null, { timeout });
  assert.equal(await page.locator("[data-shell-error], [data-shell-not-found]").count(), 0, "Editor shell error");
  assert.ok(await page.locator("[data-shell-ready]").count(), "Editor shell readiness required");
  assert.equal(await page.locator("#semio-site").evaluate(node => JSON.parse(node.textContent ?? "{}").current), editor.variant);
  assert.equal(await page.locator("[data-site-loading]").count(), 0);
  assert.ok(editor.example);
  const label = packedLabelsV1(descriptor, editor.variant, editor.example).example[locale];
  await assertPackedExampleV1(page, label, mobile, timeout);
}

async function audit(page: Page) {
  await page.addScriptTag({ content: axe.source });
  let timer: ReturnType<typeof setTimeout> | undefined;
  const bound = new Promise<never>((_, reject) => { timer = setTimeout(() => reject(new Error("axe audit timed out")), auditTimeout); });
  try {
    return await Promise.race([page.evaluate(async () => {
      const a = (window as unknown as { axe: typeof axe }).axe;
      const result = await a.run(document, { runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"] }, resultTypes: ["violations", "incomplete"] });
      return { version: a.version, violationCount: result.violations.length, incompleteCount: result.incomplete.length, violations: result.violations.slice(0, 20).map(item => ({ id: item.id, impact: item.impact, description: item.description.slice(0, 300), helpUrl: item.helpUrl, nodeCount: item.nodes.length, targets: item.nodes.slice(0, 5).map(node => node.target.map(String).map(value => value.slice(0, 300))) })), incomplete: result.incomplete.slice(0, 20).map(item => ({ id: item.id, impact: item.impact, nodeCount: item.nodes.length })) };
    }), bound]);
  } finally { if (timer !== undefined) clearTimeout(timer); }
}

try {
  await checkpoint();
  const engines = await loadPlaywrightV1(workspace) as typeof import("playwright");
  const engine = engines[name];
  browser = await engine.launch({ headless: true, ...(name === "chromium" && !existsSync(engine.executablePath()) ? { channel: "chrome" } : {}) });
  hosted = await servePackedSiteV1(root, publicationManifestSha256); const { origin } = hosted;
  descriptor = JSON.parse((await hosted.readWfcDescriptor()).toString("utf8"));
  for (const setting of [{ locale: "en" as const, width: 1280, mobile: false }, { locale: "de" as const, width: 390, mobile: true }]) {
    const context = await browser.newContext({ locale: setting.locale, viewport: { width: setting.width, height: 844 }, ...browserContextTouchV1(name, setting.mobile) });
    try {
      for (const editor of [null, ...site.editors]) {
        const page = await context.newPage();
        const route = editor?.variant ?? "home";
        try {
          const url = new URL(editor ? "/" + editor.variant + "/" : "/", origin);
          if (editor) { assert.ok(editor.example); url.searchParams.set("example", editor.example); }
          assert.equal((await page.goto(url.href, { timeout }))?.status(), 200, "Route HTTP status");
          assert.equal(await page.locator("html").getAttribute("lang"), setting.locale, "Page language");
          if (editor) await ready(page, editor, setting.locale, setting.mobile); else assert.equal(await page.locator("h1").innerText(), site.title[setting.locale]);
          const result = await audit(page);
          reports.push({ route, ...setting, ...result });
          if (result.violationCount) failed = true;
          console.log(JSON.stringify({ browser: name, route, locale: setting.locale, width: setting.width, violations: result.violationCount, incomplete: result.incompleteCount }));
        } catch (error) {
          failed = true;
          const message = String(error).slice(0, 600);
          reports.push({ route, ...setting, error: message });
          console.error(JSON.stringify({ browser: name, route, locale: setting.locale, error: message }));
        } finally { await checkpoint(); await page.close(); }
      }
    } finally { await context.close(); }
  }
} catch (error) {
  failed = true; report.errors.push(String(error).slice(0, 600));
} finally {
  const attempt = async (label: string, run: () => Promise<void>) => { try { await run(); } catch (error) { failed = true; report.errors.push(label + ": " + String(error).slice(0, 600)); } };
  if (browser) await attempt("browser teardown", () => browser!.close());
  if (hosted) await attempt("packed host teardown", () => hosted!.close());
  report.status = failed ? "failed" : "complete";
  await checkpoint();
}
if (failed) { console.error(JSON.stringify({ browser: name, errors: report.errors })); process.exitCode = 1; }
