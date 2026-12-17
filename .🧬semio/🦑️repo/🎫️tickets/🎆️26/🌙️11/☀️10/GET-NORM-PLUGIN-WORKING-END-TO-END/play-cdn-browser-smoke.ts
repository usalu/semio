import { strict as assert } from "node:assert";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";

const releaseModule = join(process.cwd(), "🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/📦️release/🟦️.ts");
const { servePublishedPlay, installPublishedPlayRoutes } = await import(releaseModule);
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const root = await mkdtemp(join(generated, "play-cdn-"));
try {
  await Promise.all(["play", "modules"].map(family => mkdir(join(root, family))));
  const host = "modules.assets.semio-tech.com";
  await Promise.all([
    writeFile(join(root, "play/CNAME"), "play.semio-tech.com"),
    writeFile(join(root, "play/index.html"), "<!doctype html><title>Play release routing</title>"),
    writeFile(join(root, "modules/CNAME"), host),
    writeFile(join(root, "modules/_headers"), "/*\n  Access-Control-Allow-Origin: *\n"),
    writeFile(join(root, "modules/probe.txt"), "held release response"),
  ]);
  const service = servePublishedPlay(root, ["play", "modules"]);
  try {
    const browser = await chromium.launch({ channel: "chrome", headless: true });
    try {
      const context = await browser.newContext();
      await context.route("**/*", route => new URL(route.request().url()).hostname === "127.0.0.1" ? route.continue() : route.abort());
      await installPublishedPlayRoutes(context, service.origins);
      const page = await context.newPage();
      await page.goto(service.baseURL);
      const response = await page.evaluate(async url => {
        const result = await fetch(url);
        return { status: result.status, text: await result.text() };
      }, `https://${host}/probe.txt?published=1`);
      assert.deepEqual(response, { status: 200, text: "held release response" });
      console.log("Chrome read the held Play module through its published CDN URL.");
    } finally { await browser.close(); }
  } finally { await service.stop(); }
} finally { await rm(root, { force: true, recursive: true }); }
