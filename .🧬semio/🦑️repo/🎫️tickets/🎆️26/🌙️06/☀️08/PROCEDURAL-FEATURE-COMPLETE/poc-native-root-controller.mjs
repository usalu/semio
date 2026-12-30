import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";

/** 🧭 Opens the candidate under a real parent worker and checks the entry responses against the staged files. */
export async function openParentControlledPageV1(page, { url, mount, stageFile }) {
  const parent = await page.goto(new URL("/", url).href);
  assert.equal(parent?.status(), 200, "The parent Pages entry must open before the subpath.");
  await page.evaluate(async () => {
    await navigator.serviceWorker.register("/sw.js", { scope: "/" });
  });
  await page.waitForFunction(() => {
    const script = navigator.serviceWorker.controller?.scriptURL;
    return script && new URL(script).pathname === "/sw.js";
  }, undefined, { timeout: 30_000 });
  await page.addInitScript(() => {
    window.semioNativeEntryWorker = navigator.serviceWorker.controller?.scriptURL ?? null;
  });
  const responses = [];
  const record = (response) => {
    const observed = new URL(response.url());
    if (observed.origin !== url.origin || !observed.pathname.startsWith(mount)) return;
    if (response.request().resourceType() === "document" || /\.(?:m?js|css)$/u.test(observed.pathname)) responses.push(response);
  };
  page.on("response", record);
  try {
    const navigation = await page.goto(url.href);
    assert.equal(navigation?.status(), 200, "The native candidate must open at its deployment subpath.");
    const initialWorker = await page.evaluate(() => window.semioNativeEntryWorker);
    assert(initialWorker === null || (new URL(initialWorker).origin === url.origin && new URL(initialWorker).pathname === "/sw.js"), "The candidate entry has an unexpected initial worker.");
    const files = [];
    for (const response of responses) {
      const pathname = new URL(response.url()).pathname;
      const status = response.status();
      assert(status >= 200 && status < 300, `Unexpected response status ${status} for ${pathname}`);
      const file = await stageFile(pathname);
      assert(file, "The response must belong to the exact candidate.");
      const expected = await readFile(file);
      const actual = await response.body();
      assert(actual.equals(expected), `${pathname} differs from staged bytes`);
      files.push({ pathname, status, bytes: actual.length, sha256: createHash("sha256").update(actual).digest("hex"), serviceWorker: response.fromServiceWorker() });
    }
    assert(files.some(({ pathname }) => pathname === mount), "The candidate document response must be verified.");
    assert(files.some(({ pathname }) => /\.m?js$/u.test(pathname)) && files.some(({ pathname }) => /\.css$/u.test(pathname)), "Candidate JavaScript and CSS responses must be verified.");
    const activeWorker = await page.evaluate(() => navigator.serviceWorker.controller?.scriptURL ?? null);
    return { mount, parentWorker: "/sw.js", initialWorker, activeWorker, files };
  } finally {
    page.off("response", record);
  }
}
