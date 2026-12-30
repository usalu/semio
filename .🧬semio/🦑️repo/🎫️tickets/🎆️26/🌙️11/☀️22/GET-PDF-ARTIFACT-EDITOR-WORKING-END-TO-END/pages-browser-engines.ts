import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { servePagesStatic } from "./serve-pages-static.ts";
import accessibility from "./pages-accessibility-cases.json";

/** 🌐️ Boots the audited static PDF build in the selected browser engines. */
const root = resolve(process.env.PDF_STATIC_SITE ?? join(import.meta.dir, "🗑️generated", "site-pages-current"));
const output = process.env.PDF_ENGINE_OUT ?? "pages-engine-boot";
if (!/^[A-Za-z0-9][A-Za-z0-9_-]*(?:\/[A-Za-z0-9][A-Za-z0-9_-]*)?$/.test(output)) throw new Error("Invalid engine output path");
const evidence = join(import.meta.dir, "🗑️generated", output);
await mkdir(evidence, { recursive: true });
const require = createRequire(join(process.cwd(), "package.json"));
const playwright = require("playwright") as typeof import("playwright");
const axeSource = process.env.PDF_CHECK_ACCESSIBILITY === "1" ? await Bun.file(require.resolve("axe-core/axe.min.js")).text() : undefined;
const checkedLocales = (process.env.PDF_BROWSER_LOCALES ?? "en-US").split(",");
const requestedUrl = process.env.PDF_ENGINE_URL;
const endpoint = requestedUrl ? new URL(requestedUrl) : undefined;
if (endpoint && (endpoint.protocol !== "http:" || endpoint.hostname !== "127.0.0.1" || !endpoint.port || endpoint.pathname !== "/" || endpoint.username || endpoint.password || endpoint.search || endpoint.hash)) throw new Error("Engine URL must be a loopback HTTP origin with an explicit port");
const server = endpoint ? undefined : await servePagesStatic(root);
const siteUrl = endpoint?.href ?? server!.url.href;
const results: { engine: string; pass: boolean; details: Record<string, unknown> }[] = [];
try {
  for (const name of process.argv.slice(2).length ? process.argv.slice(2) : ["webkit", "firefox"]) {
    if (name !== "chromium" && name !== "webkit" && name !== "firefox") throw new Error(`Unknown browser engine: ${name}`);
    for (const locale of checkedLocales) {
      const profile = await mkdtemp(join(evidence, "profile-"));
      const faults: string[] = [];
      let context: import("playwright").BrowserContext | undefined;
      try {
        context = await playwright[name].launchPersistentContext(profile, { locale });
        const page = context.pages()[0] ?? await context.newPage();
        page.on("pageerror", error => faults.push(error.message));
        page.on("console", event => { if (event.type() === "error") faults.push(event.text()); });
        page.on("response", response => { if (response.status() >= 400) faults.push(`${response.status()} ${response.url()}`); });
        const started = Date.now();
        await page.goto(siteUrl, { waitUntil: "domcontentloaded" });
        await page.waitForFunction(() => document.documentElement.dataset.semioOsReady !== undefined ||
          document.documentElement.dataset.semioOsError !== undefined, undefined, { timeout: 45_000 });
        const readiness = await page.evaluate(() => ({
          ...document.documentElement.dataset,
          lang: document.documentElement.lang,
          jspi: typeof (WebAssembly as unknown as { Suspending?: unknown }).Suspending,
        }));
        assert.equal(readiness.semioOsReady, "stdio-pdf-1-7", JSON.stringify(readiness));
        const canvas = page.locator(".semio-canvas-2d-host canvas").first();
        await canvas.waitFor({ state: "visible", timeout: 15_000 });
        const painted = await canvas.evaluate((element: HTMLCanvasElement) =>
          element.getContext("2d")?.getImageData(element.width >> 1, element.height >> 1, 1, 1).data[3] === 255);
        const readyMs = Date.now() - started;
        const violations = axeSource ? await runAccessibility(page, axeSource) : [];
        const interactionError = axeSource ? await assertOwnership(page).then(() => "", error => String(error).slice(0, 1000)) : "";
        const previewDecorative = axeSource ? await page.locator(accessibility.preview).first().getAttribute("alt", { timeout: 5000 }) === "" : undefined;
        await page.screenshot({ path: join(evidence, `${name}-${locale}.png`) });
        const pass = painted && readiness.lang.startsWith(locale.slice(0, 2)) && faults.length === 0 && violations.length === 0 && !interactionError && previewDecorative !== false;
        results.push({ engine: name, pass, details: { locale, readiness, painted, readyMs, faults, violations, interactionError, previewDecorative } });
      } catch (error) {
        results.push({ engine: name, pass: false, details: { locale, error: String(error).slice(0, 1200), faults: faults.slice(0, 8) } });
      } finally {
        await context?.close();
        await rm(profile, { recursive: true, force: true });
      }
    }
  }
} finally {
  server?.stop(true);
  await writeFile(join(evidence, "results.json"), JSON.stringify(results, null, 2));
}
for (const result of results) console.log(JSON.stringify(result));
process.exitCode = results.length > 0 && results.every(result => result.pass) ? 0 : 1;

/** ♿️ Checks WCAG A and AA rules through an independent browser oracle. */
async function runAccessibility(page: import("playwright").Page, source: string) {
  await page.addScriptTag({ content: source });
  return page.evaluate(async (tags) => {
    const { axe } = window as typeof window & { axe: typeof import("axe-core") };
    const result = await axe.run({ runOnly: { type: "tag", values: tags } });
    return result.violations.map(({ id, impact, nodes }) => ({ id, impact, count: nodes.length, samples: nodes.map(({ target, html, failureSummary, any, all, none }) => ({ target, html, failureSummary, related: [...any, ...all, ...none].flatMap(check => check.relatedNodes) })) }));
  }, accessibility.tags);
}

/** 🧭️ Checks named controls and keyboard disclosure on the actual editor shell. */
async function assertOwnership(page: import("playwright").Page) {
  const section = page.locator(accessibility.section).first();
  const expanded = await section.getAttribute("aria-expanded");
  const ownerId = await section.getAttribute("aria-owns");
  assert.equal(await section.getAttribute("role"), "treeitem");
  assert.equal(expanded, "true");
  assert(ownerId && await page.evaluate(id => document.getElementById(id)?.getAttribute("role") === "group", ownerId));
  await section.focus();
  await section.press("ArrowRight");
  const firstRow = page.locator(accessibility.firstRow);
  assert(await firstRow.evaluate(row => row === document.activeElement), "ArrowRight must move from the expanded section to its first page");
  assert.equal(await firstRow.getAttribute("aria-level"), "2");
  assert.equal(await page.locator(accessibility.dock).evaluateAll(strips => strips.every(strip => {
    const list = strip.querySelector('[role="tablist"]');
    const tabs = Array.from(strip.querySelectorAll('[role="tab"]'), tab => tab.id);
    return list !== null && list.getAttribute("aria-owns") === tabs.join(" ") &&
      list.querySelector("button") === null && strip.querySelectorAll('[role="tab"][tabindex="0"]').length === 1 &&
      Boolean(strip.querySelector('[data-slot="mode-dock-tab-close"][aria-label]'));
  })), true, "Each visible window list owns just its tabs and exposes the independent Close buttons");
}
