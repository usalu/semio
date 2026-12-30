import assert from "node:assert/strict";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = process.cwd(), generated = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/🗑️generated", pagePath = `${generated}/admission-fixture.html`;
const fixture = JSON.parse(readFileSync("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⬇️download/🌐️browser/🧪️tests/🔣️.json", "utf8"));
const modulePath = "/" + encodeURI("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⬇️download/🌐️browser/🟦️.ts");
mkdirSync(resolve(generated), { recursive: true }); writeFileSync(resolve(pagePath), "<!doctype html><title>Admission fixture</title>");
let server, browser;
try {
  server = await createServer({ configFile: false, root, logLevel: "silent", server: { host: "127.0.0.1", port: 0 } }); await server.listen();
  browser = await chromium.launch({ headless: true }); const page = await browser.newPage();
  await page.goto(new URL(encodeURI(pagePath), server.resolvedUrls.local[0]).href);
  const outcomes = await page.evaluate(async ({ modulePath, fixture }) => {
    const { browserDownloadPorts } = await import(modulePath);
    const check = async site => {
      const ports = browserDownloadPorts({ base: location.origin + "/", host: fixture.host, appChannel: fixture.appChannel, variants: [fixture.variant], fetch: async () => new Response(JSON.stringify(site)) });
      return ports.run(fixture.variant, () => {}, new AbortController().signal).catch(error => error.name);
    };
    return Promise.all([check(fixture.valid), check({ ...fixture.valid, appChannel: 29 }), check({ ...fixture.valid, schemaVersion: 2 }), check({ ...fixture.valid, firstLoad: { a: ["missing"] } })]);
  }, { modulePath, fixture });
  assert.deepEqual(outcomes, ["unstored", "OutdatedBuildError", "Error", "UnavailableEditorError"]);
  console.log("Chromium browser admission outcomes", JSON.stringify(outcomes));
} finally { await browser?.close(); await server?.close(); rmSync(resolve(pagePath), { force: true }); }
