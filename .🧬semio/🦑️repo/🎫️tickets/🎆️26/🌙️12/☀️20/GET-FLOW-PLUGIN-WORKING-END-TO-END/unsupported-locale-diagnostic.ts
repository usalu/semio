/** 🌐️ Receipt-bound unsupported-locale picker diagnostic; not an acceptance or promotion proof. */
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, realpath, rename, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import type { Page } from "playwright";
import { Flow, texts, watchPageErrors, watchSiteRequests } from "./flow-acceptance";
import { admitCandidateComponents } from "./candidate-components";
import { serveFlowSiteV1 } from "./site/serve";
import { unsupportedLocaleVerdict, type LocaleObservation } from "./site/unsupported-locale-verdict";
import { SITE_MANIFEST, readSitePromotionCandidateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

if (!process.argv[2] || process.argv.length > 4) throw Error("Give a published candidate folder and optional Chrome channel");
const repository = resolve(import.meta.dir, "../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(repository, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = await import(join(repository, "node_modules/playwright/index.mjs"));
const { expect: baseExpect } = await import(join(repository, "node_modules/@playwright/test/index.mjs"));
const expect = baseExpect.configure({ timeout: 30_000 });
const candidate = await realpath(process.argv[2]), manifest = join(candidate, SITE_MANIFEST);
const receiptHash = async () => createHash("sha256").update(await readFile(manifest)).digest("hex");
const receiptSha256 = await receiptHash(), checked = await readSitePromotionCandidateV1(candidate, receiptSha256);
const files = new Map(checked.files.map(({ path, sha256 }) => [path, sha256]));
const output = join(import.meta.dir, "🗑️generated", "acceptance"); await mkdir(output, { recursive: true });
const reportRoot = await mkdtemp(join(output, `unsupported-locale-${checked.release}-`));
const server = await serveFlowSiteV1(candidate, 0, files), cases: Record<string, unknown>[] = [];
let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;

/** 🗂️ Reads the last explicit locale from the shell-owned preference event log. */
async function storedLocale(page: Page): Promise<string | null> {
  return page.evaluate(() => {
    const raw = localStorage.getItem("semio.os.config");
    if (raw === null) return null;
    const config = JSON.parse(raw);
    if (config?.version !== 1 || typeof config.preferences !== "object" || config.preferences === null) throw Error("Malformed shell config");
    const eventsRaw = config.preferences["os.config.ui-preferences"];
    if (eventsRaw === undefined) return null;
    if (typeof eventsRaw !== "string") throw Error("Malformed preference log");
    const log = JSON.parse(eventsRaw);
    if (log?.version !== 1 || !Array.isArray(log.events)) throw Error("Malformed preference events");
    const events = log.events.filter((event: any) => event?.mutation === "setLocale");
    if (events.some((event: any) => typeof event.locale !== "string")) throw Error("Malformed locale event");
    return events.at(-1)?.locale ?? null;
  });
}
try {
  const descriptors = await admitCandidateComponents(server.origin, checked.release, files);
  browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--enable-gpu", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])], ...(process.argv[3] ? { channel: process.argv[3] } : {}) });
  for (const chosen of ["en", "de"] as const) {
    const context = await browser.newContext({ locale: "fr-FR", viewport: { width: 1600, height: 1000 }, acceptDownloads: true });
    const entry: Record<string, unknown> = { chosen, passed: false };
    try {
      await context.addInitScript(() => {
        Object.defineProperty(Navigator.prototype, "languages", { configurable: true, get: () => ["fr-FR"] });
        Object.defineProperty(Navigator.prototype, "language", { configurable: true, get: () => "fr-FR" });
      });
      const page = await context.newPage(), errors = watchPageErrors(page), requests = watchSiteRequests(page, server.origin, checked.release);
      entry.errors = errors; entry.requests = requests;
      await page.goto(server.origin.href, { waitUntil: "domcontentloaded", timeout: 90_000 });
      const picker = page.locator('main[role="group"][data-slot="shell-locale-picker"]');
      await expect(picker).toBeVisible({ timeout: 90_000 });
      const flow = new Flow(page, texts(chosen));
      const platform = await page.evaluate(() => [...navigator.languages]);
      const buttons = await picker.locator("button[data-locale]").evaluateAll(elements => elements.map(element => ({
        id: element.getAttribute("data-locale") ?? "", name: (element.textContent ?? "").trim(),
        selected: ["aria-pressed", "aria-selected", "aria-checked", "aria-current"].some(name => { const value = element.getAttribute(name); return value !== null && value !== "false"; }) || element === document.activeElement,
      })));
      const before = { platform, picker: await picker.isVisible(), buttons, storedBefore: await storedLocale(page), graphBefore: await flow.graph.isVisible() };
      if (before.platform.length !== 1 || before.platform[0] !== "fr-FR" || before.storedBefore !== null || before.graphBefore || before.buttons.length !== 2 || before.buttons.some(row => row.selected)) throw Error("Unsupported-locale picker precondition was not observed");
      await picker.locator(`button[data-locale="${chosen}"]`).click();
      await expect(flow.graph).toBeVisible({ timeout: 90_000 });
      await expect.poll(() => page.locator("html").getAttribute("lang")).toBe(chosen);
      await expect.poll(() => storedLocale(page)).toBe(chosen);
      const state = async () => ({ lang: await page.locator("html").getAttribute("lang") ?? "", stored: await storedLocale(page), graph: await flow.graph.isVisible(), picker: await picker.isVisible() });
      const after = await state();
      await page.reload({ waitUntil: "domcontentloaded", timeout: 90_000 });
      await expect(flow.graph).toBeVisible({ timeout: 90_000 });
      await expect.poll(() => page.locator("html").getAttribute("lang")).toBe(chosen);
      await expect.poll(() => storedLocale(page)).toBe(chosen);
      const reload = await state();
      const observation: LocaleObservation = { ...before, chosen, after, reload, errors: [...errors], requests: [...requests] };
      entry.observation = observation; entry.passed = unsupportedLocaleVerdict(observation);
      if (!entry.passed) entry.error = "Observed facts did not satisfy the unsupported-locale contract";
    } catch (error) { entry.error = String(error instanceof Error ? error.message : error).slice(0, 2000); }
    finally { await context.close(); }
    cases.push(entry);
  }
  const receiptUnchanged = await receiptHash().then(hash => hash === receiptSha256, () => false);
  const passed = receiptUnchanged && cases.length === 2 && cases.every(row => row.passed === true);
  const report = { kind: "unsupported-locale-diagnostic", candidate, release: checked.release, receiptSha256, receiptUnchanged, descriptors, browserChannel: process.argv[3] ?? "bundled-chromium", cases, passed, limitation: "Same-context reload, not browser restart or cross-device persistence; no acceptance or promotion authority." };
  const path = join(reportRoot, "unsupported-locale.json"); await writeFile(path + ".new", JSON.stringify(report, null, 2) + "\n"); await rename(path + ".new", path);
  console.log(`Unsupported locale diagnostic ${passed ? "passed" : "failed"}: ${path}`); if (!passed) process.exitCode = 1;
} finally { await browser?.close(); await server.close(); }
