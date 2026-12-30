import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { chromium, expect } from "@playwright/test";
import { publishBrowserProof } from "./browser-proof.mjs";
import manifest from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🔣️.json" with { type: "json" };
const root = resolve(process.argv[2]), listing = JSON.parse(await readFile(join(root, "🔣️site.json"), "utf8"));
assert.equal(listing.availability.generation2d, false);
const files = new Set(["🔣️site.json", ...listing.files.map(row => row.path)]);
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
 const path = decodeURIComponent(new URL(request.url).pathname);
 if (!path.startsWith("/poc/")) return new Response("Not found", { status: 404 });
 const file = path.slice(5) || "index.html";
 return files.has(file) ? new Response(Bun.file(join(root, file))) : new Response("Not found", { status: 404 });
} });
let browser;
try {
 browser = await chromium.launch({ args: ["--disable-gpu"] });
 const page = await browser.newPage({ locale: "de-DE", viewport: { width: 390, height: 844 } });
 const requested = [], errors = [];
 page.on("request", request => requested.push(new URL(request.url()).pathname));
 page.on("pageerror", error => errors.push(error.message));
 page.on("response", response => { if (response.status() >= 400) errors.push(response.status() + " " + response.url()); });
 await page.addInitScript(() => {
  window.persistenceCalls = 0;
  Object.defineProperty(navigator.storage, "persist", { configurable: true, value: async () => { window.persistenceCalls++; return false; } });
 });
 assert.equal((await page.goto(new URL("/poc/?locale=de#/generation2d", server.url).href)).status(), 200);
 await expect(page.getByText(manifest.labels.de.unavailable, { exact: true })).toBeVisible();
 await page.waitForLoadState("networkidle");
 const calls = await page.evaluate(() => window.persistenceCalls);
 const native = requested.filter(path => /\.wasm(?:\.gz\.bin)?$|renderer-modules|plugin-modules|extension-modules/u.test(decodeURIComponent(path)));
 console.log(JSON.stringify({ build: listing.build, calls, native, requested }));
 assert.equal(calls, 0, "An unavailable direct editor must not ask for durable storage.");
 assert.deepEqual(native, []); assert.deepEqual(errors, []);
 const proof = await publishBrowserProof(root, { "preview-direct-unavailable.json": JSON.stringify({ build: listing.build, calls, native, requested }) + "\n", "preview-direct-unavailable.png": await page.screenshot() });
 console.log("Direct unavailable editor stayed inert:", proof);
} finally { await browser?.close(); server.stop(true); }
