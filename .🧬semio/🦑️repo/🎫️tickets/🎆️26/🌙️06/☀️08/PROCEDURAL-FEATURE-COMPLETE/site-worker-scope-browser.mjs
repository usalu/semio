import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium } from "@playwright/test";

const source = process.argv[2];
assert(source);
const worker = await readFile(source + "/🛰️worker/🟨️.js", "utf8");
const client = new Bun.Transpiler({ loader: "ts" }).transformSync(await readFile(source + "/⬇️download/🌐️browser/🛰️worker.ts", "utf8"));
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const { pathname } = new URL(request.url);
    const child = pathname.startsWith("/poc/");
    const route = child ? pathname.slice(5) : pathname.slice(1);
    const build = child ? "preview" : "root";
    const identity = (child ? "a" : "b").repeat(64);
    if (route === "sw.js") return new Response(worker, { headers: { "content-type": "text/javascript" } });
    if (route === "client.js") return new Response(client, { headers: { "content-type": "text/javascript" } });
    if (route.endsWith("site.json")) return Response.json({ build, pageIdentity: identity, files: [{ path: "client.js" }] });
    if (route !== "" && route !== "index.html") return new Response(null, { status: 404 });
    return new Response(`<!doctype html><head><meta name="semio-page-identity" content="${identity}"></head><h1>${build}</h1>
<script type="module">import { announceWorker } from "./client.js"; await announceWorker(navigator.serviceWorker, "${build}", new URL(location.href)); document.body.dataset.pinnedBy = new URL(navigator.serviceWorker.controller.scriptURL).pathname;</script>`, {
      headers: { "content-type": "text/html" },
    });
  },
});
let browser;
try {
  browser = await chromium.launch({ args: ["--disable-gpu"] });
  const context = await browser.newContext();
  const go = async (path, build) => {
    const page = await context.newPage();
    await page.goto(new URL(path, server.url).href);
    assert.equal(await page.locator("h1").textContent(), build);
    return page;
  };
  const requireControl = (page, script) => page.waitForFunction(path => document.body.dataset.pinnedBy === path, script);
  for (const [path, build] of [["/", "root"], ["/poc/", "preview"]]) {
    const page = await go(path, build);
    await requireControl(page, path + "sw.js");
    await page.reload();
    await requireControl(page, path + "sw.js");
    await page.waitForFunction(async ({ path, build }) => {
      const cache = await caches.open(`procedural-site@${encodeURIComponent(path)}:${build}`);
      return (await Promise.all(["index.html", "client.js"].map(file => cache.match(new URL(path + file, location.origin).href)))).every(Boolean);
    }, { path, build });
    await page.close();
  }
  await context.setOffline(true);
  for (const [path, build] of [["/", "root"], ["/poc/", "preview"]]) {
    const page = await go(path, build);
    await requireControl(page, path + "sw.js");
    await page.close();
  }
  console.log("Chromium confirmed separate root and preview controllers and both offline document reloads");
} finally {
  await browser?.close();
  await server.stop(true);
}
