import { ensureRepositoryBrowserPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";
import { expect, test } from "bun:test";
import cases from "./pages-diagnostics-cases.json";
import { acceptsDiagnostic } from "./pages-diagnostics.ts";

test("classifies only explicitly expected same-origin failures", () => {
  for (const { expected, ...event } of cases) expect(acceptsDiagnostic(event as Parameters<typeof acceptsDiagnostic>[0], "http://localhost:123", "/a")).toBe(expected);
});

test("Playwright reports injected responses and failed requests independently", async () => {
  ensureRepositoryBrowserPathV1(process.cwd(), process.env);
  const { chromium } = await import("playwright");
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage();
    await page.route("http://localhost:123/**", route => {
      const url = new URL(route.request().url());
      if (url.pathname === "/fail") return route.abort("failed");
      if (url.pathname === "/abort") return route.abort("aborted");
      if (url.pathname === "/a") return route.fulfill({ status: 503, headers: { "x-process-smoke-injected": "workshop-part" } });
      return route.fulfill({ status: 200, body: "ok" });
    });
    await page.goto("http://localhost:123/");
    const responsePromise = page.waitForResponse("http://localhost:123/a");
    await page.evaluate(() => fetch("/a"));
    const response = await responsePromise;
    expect(acceptsDiagnostic({ kind: "response", url: response.url(), status: response.status(), injected: response.headers()["x-process-smoke-injected"] === "workshop-part" }, "http://localhost:123", "/a")).toBe(true);
    const requestPromise = page.waitForEvent("requestfailed");
    await page.evaluate(() => fetch("/fail").catch(() => undefined));
    const request = await requestPromise;
    expect(acceptsDiagnostic({ kind: "failure", url: request.url(), reason: request.failure()?.errorText ?? "unknown", expectedCancellation: false }, "http://localhost:123")).toBe(false);
    const abortPromise = page.waitForEvent("requestfailed");
    await page.evaluate(() => fetch("/abort").catch(() => undefined));
    const aborted = await abortPromise;
    expect(aborted.failure()?.errorText).toBe("net::ERR_ABORTED");
    expect(acceptsDiagnostic({ kind: "failure", url: aborted.url(), reason: aborted.failure()?.errorText ?? "unknown", expectedCancellation: true }, "http://localhost:123")).toBe(true);
    expect(acceptsDiagnostic({ kind: "failure", url: aborted.url(), reason: aborted.failure()?.errorText ?? "unknown", expectedCancellation: false }, "http://localhost:123")).toBe(false);
  } finally { await browser.close(); }
}, 30_000);
