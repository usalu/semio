/** 🧪️ Captures actual browser requests for the published editor's startup capability fixture. */
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import { chromium } from "playwright";

const sitePath = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site";
const { renderEditorPageV1 } = await import(pathToFileURL(resolve(sitePath, "📄️pages/🟦️.ts")).href);
const fixture = await Bun.file(resolve(sitePath, "🧪️tests/🔣️.json")).json();
const { preload, entry, assetBase, cases } = fixture.editorModuleDelivery;
const shell = fixture.build["index.html"].replace("</head>", `<link rel="modulepreload" href="${preload}" crossorigin="anonymous"></head>`);
const editor = renderEditorPageV1(shell, fixture.site, "alpha", { assetBase });
const origin = "https://startup.test";
const expected = [preload, entry].map((asset) => assetBase + asset.slice(1));

const browser = await chromium.launch({ channel: process.env.XLSX_BROWSER_CHANNEL || "chrome" });
try {
  for (const row of cases) {
    const page = await browser.newPage({ locale: "de-CH" });
    try {
      await page.addInitScript(({ jspi, storage }) => {
        if (!jspi) Object.defineProperty(WebAssembly, "Suspending", { value: undefined });
        if (!storage) Object.defineProperty(window, "indexedDB", { value: undefined });
      }, row);
      const requests: string[] = [];
      await page.route(origin + "/**", (route) => {
        const path = decodeURIComponent(new URL(route.request().url()).pathname);
        if (route.request().isNavigationRequest()) return route.fulfill({ contentType: "text/html", body: editor });
        requests.push(path);
        if (path === expected[1]) return route.fulfill({ contentType: "text/javascript", body: `import ${JSON.stringify(expected[0])}; document.documentElement.dataset.entryRan="yes";` });
        if (path === expected[0]) return route.fulfill({ contentType: "text/javascript", body: "export {};" });
        return route.fulfill({ status: 200, body: "" });
      });
      await page.goto(origin + "/");
      if (row.activate) await page.waitForSelector('html[data-entry-ran="yes"]');
      else await page.getByRole("alert").filter({ hasText: /Dieser Browser/u }).waitFor();
      assert.deepEqual([...new Set(requests.filter((request) => expected.includes(request)))].sort(), row.activate ? [...expected].sort() : []);
      assert.ok(requests.some((request) => request.endsWith("/shell.css")));
      assert.equal(await page.locator("html").getAttribute("data-entry-ran"), row.activate ? "yes" : null);
      console.log(JSON.stringify({ jspi: row.jspi, storage: row.storage, editorModuleRequests: requests.filter((request) => expected.includes(request)) }));
    } finally {
      await page.close();
    }
  }
} finally {
  await browser.close();
}
