import { chromium, firefox, webkit } from "playwright";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { join, basename } from "node:path";
import assert from "node:assert/strict";
const dir = process.argv[2];
const server = createServer(async (req, res) => {
  try {
    const path = new URL(req.url, "http://localhost").pathname;
    if (path === "/unrelated.txt") return res.writeHead(200, {"Content-Type":"text/plain"}).end("Other site");
    const name = path.endsWith("/") ? "index.html" : basename(path);
    const type = {
      webmanifest: "application/manifest+json",
      json: "application/json",
      html: "text/html",
      css: "text/css",
      txt: "text/plain",
      js: "application/javascript",
      svg: "image/svg+xml",
    }[name.split(".").at(-1)];
    if (!type) throw Error();
    res.setHeader("content-type", type);
    res.end(await readFile(join(dir, name)));
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const url = "http://127.0.0.1:" + server.address().port;
const engine = process.env.TENDER_BROWSER || "chromium";
const browser = await { chromium, firefox, webkit }[engine].launch({
  ...(engine === "chromium" && process.env.CHROME_CHANNEL !== "bundled" ? { channel: process.env.CHROME_CHANNEL || "chrome" } : {}),
  headless: true,
});
try {
  const {selection}=await import(process.cwd()+"/🧪️tests/reference-selection.mjs");
  await selection(browser,url);
}finally{await browser.close();server.close()}
