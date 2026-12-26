import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { once } from "node:events";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { chromium } from "playwright";

const here = dirname(fileURLToPath(import.meta.url));
const cases = JSON.parse(readFileSync(join(here, "check-cases.json"), "utf8"));
const generated = join(here, "..", "🗑️generated");

test("site checker agrees with Chromium on relative assets in nested pages", { timeout: 20_000 }, async () => {
  mkdirSync(generated, { recursive: true });
  const root = mkdtempSync(join(generated, "check-"));
  let browser;
  try {
    browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    for (const row of cases) {
      const site = join(root, row.valid ? "valid" : "missing");
      const write = (name, body) => { const path = join(site, name); mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, body); };
      for (const name of ["index.html", "404.html", ".nojekyll", "semio-icon.svg", "semio-routes.js", "semio-boot.js", "README.md", "NOTICE.txt", "LICENSE.md"]) write(name, "");
      write("semio-site.json", JSON.stringify({ files: [], entries: [] }));
      write("settings.js", 'VITE_S_DATA_DIR:"/semio"; VITE_SEMIO_STATIC_SITE:"1";');
      write("nested/index.html", '<script src="./app.js"></script>');
      write(row.asset, 'window.assetLoaded = true;');
      const server = createServer((request, response) => {
        try { response.end(readFileSync(join(site, new URL(request.url, "http://localhost").pathname))); }
        catch { response.writeHead(404).end(); }
      });
      server.listen(0, "127.0.0.1");
      await once(server, "listening");
      try {
        const page = await browser.newPage();
        await page.goto(`http://127.0.0.1:${server.address().port}/nested/index.html`);
        assert.equal(await page.evaluate(() => window.assetLoaded === true), row.valid, row.name);
        await page.close();
      } finally { server.closeAllConnections(); server.close(); }
      let accepted = true;
      try { execFileSync(process.execPath, [join(here, "check.ts"), site], { stdio: "pipe" }); }
      catch { accepted = false; }
      assert.equal(accepted, row.valid, row.name);
    }
  } finally { await browser?.close(); rmSync(root, { recursive: true, force: true }); }
});
