// @vitest-environment node
/** 🌐️ The first view, measured in a real browser on a release build (`FIRST_VIEW_DIST`, the directory of the built site): the welcome stands in the document before any script runs, it is the largest paint of a first visit, the client replaces it without a layout shift (cumulative layout shift at most 0.02, on a phone and a desktop, on a 4x throttled processor), nothing is hydrated so nothing can mismatch (no console error or warning, no page error, no Content-Security-Policy violation), the view is gone once the client shows its screen, a returning visitor sees none, and a stored language beats the site's. Skipped where no build is named.
 *
 * @see ./🟦️.ts
 * @see ../../🏗️builder/🌐️vite/🌅️first-view/🟦️.ts */
import { createRequire } from "node:module";
import { readFileSync, existsSync } from "node:fs";
import { createServer, type Server } from "node:http";
import { dirname, extname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import course from "../../🔣️.json" with { type: "json" };

const dist = process.env.FIRST_VIEW_DIST;
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const require = createRequire(`${join(root, "node_modules")}/`);
const TYPES: Record<string, string> = { ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".webmanifest": "application/manifest+json", ".png": "image/png", ".ico": "image/x-icon" };
const BUDGET = 0.02;
const profiles = [
  { name: "phone", viewport: { width: 360, height: 740 }, isMobile: true, hasTouch: true },
  { name: "desktop", viewport: { width: 1366, height: 768 }, isMobile: false, hasTouch: false },
] as const;

type Page = { goto(url: string): Promise<unknown>; evaluate<T>(fn: () => T): Promise<T>; waitForFunction(fn: () => unknown, arg?: unknown, options?: { timeout: number }): Promise<unknown>; on(event: string, handler: (...args: never[]) => void): void; addInitScript(script: string): Promise<void>; content(): Promise<string>; innerText(selector: string): Promise<string> };
type Route = { abort(): Promise<void>; fulfill(response: { status: number; contentType: string; body: string }): Promise<void> };
type Context = { newPage(): Promise<Page>; route(pattern: RegExp, handler: (route: Route) => unknown): Promise<void>; addInitScript(script: string): Promise<void>; newCDPSession(page: Page): Promise<{ send(method: string, params?: unknown): Promise<unknown> }>; close(): Promise<void> };
type Browser = { newContext(options: unknown): Promise<Context>; close(): Promise<void> };

const OBSERVE = `(() => { const w = (window.__first = { shift: 0, lcp: null, violations: [] });
  new PerformanceObserver((l) => { for (const e of l.getEntries()) if (!e.hadRecentInput) w.shift += e.value; }).observe({ type: "layout-shift", buffered: true });
  new PerformanceObserver((l) => { for (const e of l.getEntries()) w.lcp = { t: e.startTime, inView: !!(e.element && e.element.closest("#semio-first-view")), tag: e.element ? e.element.tagName : null }; }).observe({ type: "largest-contentful-paint", buffered: true });
  document.addEventListener("securitypolicyviolation", (e) => w.violations.push(e.violatedDirective + " " + e.blockedURI)); })();`;

describe.skipIf(dist === undefined)("🌐️ first view in a browser", () => {
  let server: Server;
  let origin = "";
  let browser: Browser;
  beforeAll(async () => {
    server = createServer((request, response) => {
      const path = decodeURIComponent((request.url ?? "/").split("?")[0]!);
      let file = join(dist!, path.endsWith("/") ? `${path}index.html` : path);
      if (!existsSync(file)) file = join(dist!, "index.html");
      response.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream", "cache-control": "no-store" });
      response.end(readFileSync(file));
    });
    await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
    origin = `http://127.0.0.1:${(server.address() as { port: number }).port}`;
    browser = (await require("playwright-core").chromium.launch({ channel: "chromium", headless: true })) as Browser;
  }, 120_000);
  afterAll(async () => { await browser?.close(); await new Promise((done) => server?.close(done)); });

  async function visit(profile: (typeof profiles)[number], storage: Record<string, string>, { languages = ["de-DE", "de"], scripts = true, undecided = false, hash = "" }: { languages?: string[]; scripts?: boolean; undecided?: boolean; hash?: string } = {}) {
    const context = await browser.newContext({ viewport: profile.viewport, isMobile: profile.isMobile, hasTouch: profile.hasTouch, deviceScaleFactor: 2, locale: languages[0] });
    await context.route(/semio\.iek\.uni-hannover\.de/u, (route) => route.abort());
    if (!scripts) await context.route(/\.js(?:\?|$)/u, (route) => route.abort());
    if (undecided) {
      const html = readFileSync(join(dist!, "index.html"), "utf8").replace(/<meta http-equiv="Content-Security-Policy"[^>]*>/u, "").replace('S="de"', "S=null");
      await context.route(/\/$/u, (route) => route.fulfill({ status: 200, contentType: "text/html; charset=utf-8", body: html }));
    }
    await context.addInitScript(OBSERVE);
    await context.addInitScript(`for (const [k, v] of Object.entries(${JSON.stringify(storage)})) localStorage.setItem(k, v);`);
    const page = await context.newPage();
    const problems: string[] = [];
    page.on("console", ((message: { type(): string; text(): string; location(): { url: string } }) => { if (["error", "warning"].includes(message.type()) && !/semio\.iek\.uni-hannover\.de/u.test(message.location().url)) problems.push(`${message.type()}: ${message.text()} ${message.location().url}`); }) as never);
    page.on("pageerror", ((error: Error) => problems.push(`pageerror: ${error.message}`)) as never);
    const cdp = await context.newCDPSession(page);
    await cdp.send("Emulation.setCPUThrottlingRate", { rate: 4 });
    await page.goto(`${origin}/${hash}`);
    return { context, page, problems };
  }

  it("carries the welcome of every language in the document itself, before any script", () => {
    const html = readFileSync(join(dist!, "index.html"), "utf8");
    const before = html.slice(0, html.indexOf('<script type="module"'));
    expect(html.indexOf('<div id="semio-first-view"')).toBeGreaterThan(html.indexOf("<body>"));
    expect(html.indexOf('<div id="semio-first-view"')).toBeLessThan(html.indexOf('<div id="root">'));
    for (const language of Object.keys(course.title) as ("en" | "de")[]) {
      expect(html).toContain(course.introduction.title[language]);
      expect(html).toContain(course.introduction.paragraphs[0]![language]);
    }
    expect(before).not.toContain("semio-first-view");
    expect(html).toMatch(/<meta http-equiv="Content-Security-Policy"/u);
  });

  for (const profile of profiles) {
    it(`paints the welcome first, replaces it without a shift and without a mismatch: ${profile.name}, first visit`, async () => {
      const { context, page, problems } = await visit(profile, {});
      await page.waitForFunction(() => !document.getElementById("semio-first-view") && document.querySelector("[data-slot=introduction-info-box-title]"), undefined, { timeout: 60_000 });
      await new Promise((done) => setTimeout(done, 1500));
      const seen = await page.evaluate(() => (window as unknown as { __first: { shift: number; lcp: { inView: boolean; tag: string; t: number } | null; violations: string[] } }).__first);
      expect(seen.shift).toBeLessThanOrEqual(BUDGET);
      expect(seen.lcp?.inView).toBe(true);
      expect(seen.violations).toEqual([]);
      expect(problems).toEqual([]);
      expect(await page.evaluate(() => document.documentElement.lang === "de" && !document.getElementById("semio-first-view") && document.getElementById("root")!.children.length > 0)).toBe(true);
      await context.close();
    }, 120_000);

    it(`frames the home for a returning visitor in their stored language, as the largest paint, and the client's home replaces it without a shift: ${profile.name}`, async () => {
      const { context, page, problems } = await visit(profile, { "semio.course.architecture.introduced": "true", "semio.course.architecture.preferences": '{"locale":"en"}' });
      const standing = await page.evaluate(() => { const shown = [...document.querySelectorAll("#semio-first-view section")].filter((section) => getComputedStyle(section).display !== "none"); return { shown: shown.map((section) => `${section.className}:${section.getAttribute("lang")}`), text: shown.map((section) => section.textContent).join("|") }; });
      if (standing.shown.length > 0) {
        expect(standing.shown).toEqual(["fv-home:en"]);
        expect(standing.text).toContain("Architecture and Technology");
        expect(standing.text).not.toContain(course.introduction.title.en);
      }
      await page.waitForFunction(() => document.documentElement.lang === "en" && document.getElementById("root")!.children.length > 0, undefined, { timeout: 60_000 });
      await page.waitForFunction(() => !document.getElementById("semio-first-view"), undefined, { timeout: 30_000 });
      const seen = await page.evaluate(() => (window as unknown as { __first: { shift: number; lcp: { inView: boolean } | null } }).__first);
      expect(seen.lcp?.inView).toBe(true);
      expect(seen.shift).toBeLessThanOrEqual(BUDGET);
      expect(problems).toEqual([]);
      await context.close();
    }, 120_000);

    it(`covers nothing for a returning visitor who opens a page deep in the course: ${profile.name}`, async () => {
      const { context, page } = await visit(profile, { "semio.course.architecture.introduced": "true", "semio.course.architecture.preferences": '{"locale":"en"}' }, { scripts: false, hash: "#quizzes" });
      expect(await page.evaluate(() => document.documentElement.hasAttribute("data-first-view-home"))).toBe(false);
      expect(await page.evaluate(() => { const view = document.getElementById("semio-first-view"); return view === null || getComputedStyle(view).display === "none"; })).toBe(true);
      await context.close();
    }, 120_000);

    it(`shows the stored language's welcome while no script has run: ${profile.name}`, async () => {
      const { context, page } = await visit(profile, { "semio.course.architecture.preferences": '{"locale":"en"}' }, { scripts: false });
      expect(await page.evaluate(() => document.documentElement.getAttribute("data-first-view"))).toBe("en");
      const text = await page.evaluate(() => [...document.querySelectorAll("#semio-first-view section")].filter((section) => getComputedStyle(section).display !== "none").map((section) => section.textContent).join("|"));
      expect(text).toContain(course.introduction.title.en);
      await context.close();
    }, 120_000);
  }

  it("is the language-neutral shell where the site names no language and the browser's list names none the course speaks", async () => {
    const { context, page } = await visit(profiles[0], {}, { languages: ["fr-FR", "it"], scripts: false, undecided: true });
    expect(await page.evaluate(() => document.documentElement.getAttribute("data-first-view"))).toBe("choose");
    expect(await page.evaluate(() => document.documentElement.hasAttribute("lang"))).toBe(false);
    const text = await page.evaluate(() => [...document.querySelectorAll("#semio-first-view section")].filter((section) => getComputedStyle(section).display !== "none").map((section) => section.textContent).join("|"));
    expect(text).toBe(`${course.title.en} · ${course.title.de}English · Deutsch`);
    await context.close();
  }, 120_000);
});
