import { ensureRepositoryBrowserPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";
import { expect, test } from "bun:test";
import fixture from "./pages-observation-cases.json";
import { assertDeferredUnused, catalogDelta } from "./pages-observation.ts";

test("pre-demand checkpoint detects deferred requests", () => {
  expect(() => assertDeferredUnused(new Set())).not.toThrow();
  expect(() => assertDeferredUnused(new Set(["/part"]))).toThrow();
});

test("catalog observations report the interval only", () => {
  expect(catalogDelta(fixture.before, fixture.after)).toEqual(fixture.expected);
});

test("Playwright request and browser resource timing agree with an interval", async () => {
  ensureRepositoryBrowserPathV1(process.cwd(), process.env);
  const { chromium } = await import("playwright");
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage();
    let requests = 0;
    page.on("request", request => { if (new URL(request.url()).pathname === "/part") requests++; });
    await page.route("http://localhost:123/**", route => route.fulfill({ status: 200, body: "content" }));
    await page.goto("http://localhost:123/");
    const snapshot = async () => ({ requests, transferBytes: await page.evaluate(() => performance.getEntriesByName(location.origin + "/part").reduce((sum, entry) => sum + (entry as PerformanceResourceTiming).transferSize, 0)), time: 0 });
    const before = await snapshot();
    await page.evaluate(() => fetch("/part"));
    const after = await snapshot();
    expect(catalogDelta(before, after)).toEqual({ requests: 1, transferBytes: after.transferBytes, visibleMs: 0 });
  } finally { await browser.close(); }
}, 30_000);
