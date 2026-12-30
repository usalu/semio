/** 🖼 Receipt-pinned XLSX viewer cached-chart, PNG, progressive JPEG and uncached fallback smoke. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { journeyLedger } from "./journey-ledger.mjs";
const cases = ["fixture", "viewer-import", "picture", "progressive-picture", "cached-chart", "uncached-fallback", "unsupported-chart", "marker-chart", "links", "external-link-open", "notes", "threads"] as const;
const args = process.argv.slice(2);
if (args.includes("--list")) { assert.equal(args.length, 1, "--list cannot be combined with a journey run"); console.log(cases.join("\n")); process.exit(0); }
assert(args.every(arg => arg === "en" || arg === "de" || arg.startsWith("--url=") || arg.startsWith("--receipt-sha256=")), "unknown argument");
const url = args.find(arg => arg.startsWith("--url="))?.slice(6) ?? "http://127.0.0.1:6290/";
const receipt = args.find(arg => arg.startsWith("--receipt-sha256="))?.slice("--receipt-sha256=".length) ?? "";
assert(/^[a-f0-9]{64}$/u.test(receipt), "provide --receipt-sha256=<candidate site receipt SHA-256>");
const locales = args.filter((arg): arg is "en" | "de" => arg === "en" || arg === "de"); if (!locales.length) locales.push("en", "de");
assert.equal(new Set(locales).size, locales.length, "duplicate locale");
const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, "🗑️generated", "viewer-rich-journey"); mkdirSync(out, {recursive: true});
const ledger = journeyLedger(join(out, "verdicts.json"), url, receipt, locales, [...cases, "receipt"]);
const verdicts = ledger.verdicts as {locale: string; step: string; status: "pass" | "fail"; detail?: string}[];
const fixture = JSON.parse(readFileSync(join(here, "viewer-rich-fixture.json"), "utf8")) as {file: string; sheet: string; values: number[]; picture: {sha256: string; width: number; height: number}; progressivePicture: {sha256: string; width: number; height: number}; links: {external: string; values: Record<string, string>}; notes: {hidden: string}; threads: {hidden: string}; locales: Record<"en" | "de", {picture: string; progressivePicture: string; cached: string; uncached: string; unsupportedChart: string; markerChart: string; links: string[]; openLink: string; note: string; threads: string[]}>};
const { verifyServedReceipt } = await import("./xlsx-release-receipt.ts");
const { session, root } = await import("./xlsx-window-model-harness.ts");
const dialect = process.env.XLSX_DIALECT ?? "transitional";
assert(["base", "transitional", "*"].includes(dialect), "this fixture supports transitional or wildcard Base, not Strict");
const app = `s.stdio.xlsx@ecma-376/${dialect === "base" ? "*" : dialect}`;
const python = process.env.XLSX_ORACLE_PYTHON ?? join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");
let failed = false;
const oracle = (mode: string, path: string) => {
  const result = spawnSync(python, ["-I", "-W", "ignore", join(here, "viewer-rich-oracle.py"), mode, path], {encoding: "utf8", timeout: 120_000});
  assert.equal(result.status, 0, `independent ${mode} oracle: ${result.stderr.slice(0, 1000)} ${result.error?.message ?? ""}`);
};
await verifyServedReceipt(url, receipt);
for (const locale of locales) {
  const dir = join(out, locale); mkdirSync(dir, {recursive: true});
  const s = await session(locale, url, dir); const {page, waitFor} = s;
  let current = "fixture";
  const step = async (name: typeof cases[number], action: () => Promise<void>) => { current = name; await action(); verdicts.push({locale, step: name, status: "pass"}); console.log(`[${locale}] PASS ${name}`); };
  try {
    const source = join(dir, "input.xlsx"); await step("fixture", async () => { oracle("create", source); oracle("check", source); });
    const grid = page.getByRole("grid", {name: fixture.sheet, exact: true}).first();
    const body = page.locator('[data-ui-node-key="xlsx-viewer-sheet-body"]').first();
    await step("viewer-import", async () => {
      await s.boot(); assert(s.verdicts.every(v => v.status !== "fail"), "shell boot or locale failed");
      const opened = await s.openViaPicker(readFileSync(source), fixture.file, 1, `${app}#editor`);
      assert(opened.opened.length > 0, `file did not open: ${JSON.stringify(opened.notes)}`);
      await page.locator('[id="playground.navbar.roles.viewer"]').click({timeout: 30_000});
      assert(await waitFor(60_000, () => page.locator(`[id="playground.navbar.roles.viewer"][data-app-id=${JSON.stringify(`${app}#viewer`)}][aria-pressed="true"]`).isVisible()), `selected app is not ${app}#viewer`);
      await grid.waitFor({state: "visible", timeout: 120_000});
      await body.waitFor({state: "attached", timeout: 60_000});
    });
    const caption = (key: string) => body.locator(`[data-ui-node-key="${key}"]`).first();
    const image = (key: string) => body.locator(`img[data-ui-node-key="${key}"]`).first();
    const ready = async (key: string) => {
      const node = image(key); await node.waitFor({state: "attached", timeout: 60_000});
      assert(await waitFor(90_000, () => node.evaluate(element => (element as HTMLImageElement).complete && (element as HTMLImageElement).naturalWidth > 0).catch(() => false)), `${key} did not decode`);
      await node.scrollIntoViewIfNeeded({timeout: 30_000}); assert(await node.isVisible(), `${key} is not visible`);
      return node;
    };
    await step("picture", async () => {
      assert(await waitFor(60_000, async () => (await caption("xlsx-picture-0").textContent().catch(() => ""))?.trim() === fixture.locales[locale].picture), "picture caption did not report a displayed preview");
      const node = await ready("xlsx-picture-image-0"); assert.equal(await node.getAttribute("alt"), fixture.locales[locale].picture);
      const actual = await node.evaluate(async element => {
        const image = element as HTMLImageElement; const bytes = await (await fetch(image.currentSrc)).arrayBuffer();
        const digest = await crypto.subtle.digest("SHA-256", bytes);
        return {width: image.naturalWidth, height: image.naturalHeight, sha256: [...new Uint8Array(digest)].map(x => x.toString(16).padStart(2, "0")).join("")};
      });
      assert.deepEqual(actual, {width: fixture.picture.width, height: fixture.picture.height, sha256: fixture.picture.sha256}, "rendered PNG differs from embedded bytes");
    });
    await step("progressive-picture", async () => {
      assert(await waitFor(60_000, async () => (await caption("xlsx-picture-1").textContent().catch(() => ""))?.trim() === fixture.locales[locale].progressivePicture), "progressive JPEG caption did not report a displayed preview");
      const node = await ready("xlsx-picture-image-1"); assert.equal(await node.getAttribute("alt"), fixture.locales[locale].progressivePicture);
      const actual = await node.evaluate(async element => {
        const image = element as HTMLImageElement; const bytes = await (await fetch(image.currentSrc)).arrayBuffer();
        const digest = await crypto.subtle.digest("SHA-256", bytes);
        return {width: image.naturalWidth, height: image.naturalHeight, sha256: [...new Uint8Array(digest)].map(x => x.toString(16).padStart(2, "0")).join("")};
      });
      assert.deepEqual(actual, {width: fixture.progressivePicture.width, height: fixture.progressivePicture.height, sha256: fixture.progressivePicture.sha256}, "rendered progressive JPEG differs from embedded bytes");
    });
    await step("cached-chart", async () => {
      assert(await waitFor(60_000, async () => (await caption("xlsx-chart-caption").textContent().catch(() => ""))?.trim() === fixture.locales[locale].cached), "cached chart caption mismatch or preview unavailable");
      const node = await ready("xlsx-chart-image"); assert.equal(await node.getAttribute("alt"), fixture.locales[locale].cached);
      const facts = await node.evaluate(async element => {
        const image = element as HTMLImageElement; const body = await (await fetch(image.currentSrc)).text();
        const svg = new DOMParser().parseFromString(body, "image/svg+xml");
        const bars = [...svg.querySelectorAll('rect[fill="#1769aa"]')].map(rect => Number(rect.getAttribute("height")));
        return {width: image.naturalWidth, height: image.naturalHeight, root: svg.documentElement.localName, bars};
      });
      assert.equal(facts.root, "svg"); assert.deepEqual([facts.width, facts.height], [320, 160]);
      assert.equal(facts.bars.length, 3); for (const [index, height] of [40, 120, 100].entries()) assert(Math.abs(facts.bars[index] - height) < 0.01, `bar ${index} has height ${facts.bars[index]}`);
    });
    await step("uncached-fallback", async () => {
      assert(await waitFor(60_000, async () => (await caption("xlsx-chart-caption-1").textContent().catch(() => ""))?.trim() === fixture.locales[locale].uncached), "uncached fallback caption mismatch");
      await caption("xlsx-chart-caption-1").scrollIntoViewIfNeeded({timeout: 30_000});
      assert(await caption("xlsx-chart-caption-1").isVisible(), "uncached fallback caption is not visible");
      assert.equal(await image("xlsx-chart-image-1").count(), 0, "uncached chart incorrectly has a rendered preview");
    });
    await step("unsupported-chart", async () => {
      assert(await waitFor(30_000, async () => (await caption("xlsx-chart-caption-2").textContent().catch(() => ""))?.trim() === fixture.locales[locale].unsupportedChart), "unsupported cached chart caption is missing");
      assert.equal(await image("xlsx-chart-image-2").count(), 0, "unsupported chart produced an image");
    });
    await step("marker-chart", async () => {
      assert(await waitFor(30_000, async () => (await caption("xlsx-chart-caption-3").textContent().catch(() => ""))?.trim() === fixture.locales[locale].markerChart), "line chart marker caption is missing");
      const node = await ready("xlsx-chart-image-3");
      assert.equal(await node.getAttribute("alt"), fixture.locales[locale].markerChart);
      const geometry = await node.evaluate(async element => {
        const image = element as HTMLImageElement;
        const svg = new DOMParser().parseFromString(await (await fetch(image.currentSrc)).text(), "image/svg+xml");
        const line = svg.querySelector("polyline");
        const points = (line?.getAttribute("points") ?? "").trim().split(/\s+/).map(point => point.split(",").map(Number));
        const squares = [...svg.querySelectorAll('rect[fill="#1769aa"]')].map(rect => ["x", "y", "width", "height"].map(key => Number(rect.getAttribute(key))));
        return {points, squares};
      });
      assert.equal(geometry.points.length, fixture.values.length);
      assert.equal(geometry.squares.length, fixture.values.length);
      for (const [index, [left, top, width, height]] of geometry.squares.entries()) {
        const [x, y] = geometry.points[index];
        assert(Math.abs(width - 9.6) < 0.01 && Math.abs(height - 9.6) < 0.01);
        assert(Math.abs(left + width / 2 - x) < 0.01 && Math.abs(top + height / 2 - y) < 0.01);
      }
    });
    await step("links", async () => {
      const firstRow = grid.locator('[data-table-row-index="0"]').first();
      const visibleValue = (column: number) => firstRow.locator(`[role="gridcell"][data-table-column-index="${column}"] p[data-ui-node-key]`).first().evaluate(element => [...element.childNodes].filter(node => node.nodeType === Node.TEXT_NODE).map(node => node.textContent ?? "").join("").trim()).catch(() => "");
      assert(await waitFor(60_000, async () => await visibleValue(0) === fixture.links.values.A1 && await visibleValue(1) === fixture.links.values.B1), "original hyperlink cell values are missing");
      assert(!(await grid.textContent() ?? "").includes(fixture.links.values.C1), "hidden-column cell value is rendered");
      for (const [index, expected] of fixture.locales[locale].links.entries()) {
        const node = caption(`xlsx-link-caption-${index}`);
        assert(await waitFor(60_000, async () => (await node.textContent().catch(() => ""))?.trim() === expected), `localized hyperlink caption ${index} mismatch`);
        await node.scrollIntoViewIfNeeded({timeout: 30_000}); assert(await node.isVisible(), `hyperlink caption ${index} is not visible`);
        const interactive = await node.evaluate(element => element.matches("a,button,[role=link],[href],[onclick]") || !!element.closest("a,button,[role=link],[href],[onclick]") || !!element.querySelector("a,button,[role=link],[href],[onclick]"));
        assert.equal(interactive, false, `hyperlink caption ${index} exposes an activation target`);
      }
      assert.equal(await caption("xlsx-link-caption-2").count(), 0, "hidden-column hyperlink caption is rendered");
      let navigations = 0, popups = 0, requests = 0;
      const moved = (frame: import("playwright").Frame) => { if (frame === page.mainFrame()) navigations++; };
      const popup = (newPage: import("playwright").Page) => { popups++; void newPage.close(); };
      const intercept = (route: import("playwright").Route) => { requests++; return route.abort(); };
      page.on("framenavigated", moved); page.on("popup", popup); await page.route("https://example.test/**", intercept);
      try {
        const priorUrl = page.url(); await caption("xlsx-link-caption-0").click(); await caption("xlsx-link-caption-1").click(); await page.waitForTimeout(500);
        assert.equal(page.url(), priorUrl); assert.deepEqual([navigations, popups, requests], [0, 0, 0], "caption click attempted navigation");
      } finally { page.off("framenavigated", moved); page.off("popup", popup); await page.unroute("https://example.test/**", intercept); }
    });
    await step("external-link-open", async () => {
      const currentUrl = page.url();
      const destination = fixture.links.external;
      const button = body.getByRole("button", { name: fixture.locales[locale].openLink, exact: true });
      await button.waitFor({state: "visible", timeout: 60_000});
      assert.equal(await caption("xlsx-open-link-1").count(), 0, "internal link should not expose an external control");
      const context = page.context();
      const intercept = (route: import("playwright").Route) => route.fulfill({ contentType: "text/html", body: "<title>Worksheet link destination</title>" });
      await context.route(destination, intercept);
      try {
        for (const activate of [() => button.click(), () => button.press("Enter")]) {
          const [popup] = await Promise.all([page.waitForEvent("popup", {timeout: 60_000}), activate()]);
          try {
            await popup.waitForURL(destination, {timeout: 30_000});
            assert(await popup.evaluate(() => window.opener === null), "the external page can reach the workbook window");
            assert.equal(page.url(), currentUrl, "opening a link moved the workbook window");
          } finally { await popup.close(); }
        }
      } finally { await context.unroute(destination, intercept); }
    });
    await step("notes", async () => {
      const node = caption("xlsx-note-caption-0");
      assert(await waitFor(60_000, async () => (await node.textContent().catch(() => ""))?.trim() === fixture.locales[locale].note), "localized visible note caption mismatch");
      await node.scrollIntoViewIfNeeded({timeout: 30_000}); assert(await node.isVisible(), "visible note caption is not visible");
      assert(!(await body.textContent() ?? "").includes(fixture.notes.hidden), "hidden note text is exposed in the viewer");
    });
    await step("threads", async () => {
      for (const [index, expected] of fixture.locales[locale].threads.entries()) {
        const node = caption(`xlsx-note-caption-${index + 1}`);
        assert(await waitFor(60_000, async () => (await node.textContent().catch(() => ""))?.trim() === expected), `localized threaded comment ${index} mismatch`);
        await node.scrollIntoViewIfNeeded({timeout: 30_000}); assert(await node.isVisible(), `threaded comment ${index} not visible`);
      }
      assert.equal(await caption("xlsx-note-caption-3").count(), 0, "hidden threaded comment caption is rendered");
      assert(!(await body.textContent() ?? "").includes(fixture.threads.hidden), "hidden threaded comment text is exposed");
      assert((await page.evaluate(() => document.documentElement.lang)).startsWith(locale), "locale changed during journey");
      assert(await page.locator(`[id="playground.navbar.roles.viewer"][data-app-id=${JSON.stringify(`${app}#viewer`)}][aria-pressed="true"]`).isVisible(), "active viewer changed during journey");
      assert.deepEqual(s.faults, [], "page or shell fault during journey");
      await s.shot("viewer-rich-complete");
    });
  } catch (error) {
    failed = true; verdicts.push({locale, step: current, status: "fail", detail: String(error).slice(0, 1200)});
    await s.shot(`failed-${current}`).catch(() => undefined); console.error(`[${locale}] FAIL ${current}: ${String(error)}`);
  } finally {
    await s.browser.close();
    try { await verifyServedReceipt(url, receipt); verdicts.push({locale, step: "receipt", status: "pass"}); } catch (error) { failed = true; verdicts.push({locale, step: "receipt", status: "fail", detail: String(error).slice(0, 1200)}); }
    ledger.checkpoint();
  }
}
if (!ledger.finish()) failed = true;
if (failed) process.exitCode = 1;
