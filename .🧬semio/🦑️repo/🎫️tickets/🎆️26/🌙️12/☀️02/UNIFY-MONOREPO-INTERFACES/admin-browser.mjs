import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { createServer } from "node:http";
import { resolve, extname, sep } from "node:path";
import { chromium } from "playwright";

const directory = fileURLToPath(new URL("./🗑️generated/admin/", import.meta.url));
const scenarios = JSON.parse(await readFile(new URL("./admin-layout.json", import.meta.url)));
const types = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".woff2": "font/woff2", ".svg": "image/svg+xml" };
const server = createServer(async (req, res) => {
  const relative = decodeURIComponent(new URL(req.url, "http://localhost").pathname).replace(/^\/admin\//u, "");
  const target = resolve(directory, relative || "index.html");
  if (!target.startsWith(resolve(directory) + sep)) return res.writeHead(404).end();
  try {
    const data = await readFile(target);
    res.writeHead(200, {"Content-Type": types[extname(target)] ?? "application/octet-stream"}).end(data);
  } catch { res.writeHead(404).end(); }
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
let browser;
try {
  try { browser = await chromium.launch(); } catch { browser = await chromium.launch({ channel: "chrome" }); }
  for (const {width,height,locale,columns} of scenarios) {
    const page = await browser.newPage({ viewport: {width,height}, locale });
    await page.route("**/admin/api/overview", route => route.fulfill({ json: { counts: { spaces: 4, users: 5, connections: 6 }, backends: {sqlite: true}, dataDirBytes: 512, headSeq: 13, openArtifacts: 2 } }));
    await page.goto(`http://127.0.0.1:${server.address().port}/admin/`);
    const tiles = page.locator('[data-slot="admin-stat-tile"]');
    await tiles.first().waitFor();
    assert.equal(await tiles.count(), 7);
    const rects = await tiles.evaluateAll(nodes => nodes.map(n => {const r=n.getBoundingClientRect();return [r.y,r.right,r.left]}));
    assert.equal(rects.filter(r=>r[0]===rects[0][0]).length, columns);
    assert.ok(rects.every(r=>r[1]<=width+1 && r[2]>=-1));
    console.log(`${width} × ${height} ${locale} — ${columns} columns; all seven figures fit.`);
    await page.close();
  }
} finally { await browser?.close(); server.close(); }
