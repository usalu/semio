import assert from "node:assert/strict";
import { chromium } from "playwright";

const build = await Bun.build({ entrypoints: ["🧰️framework/🔨️modules/🖱️ui/🎨️styling/🌓️theme/🌈️color/🟦️.ts"], target: "browser", format: "esm" });
assert.ok(build.success, build.logs.join("\n"));
const module = await build.outputs[0]!.text();
const browser = await chromium.launch({ channel: "chrome" });
try {
 const page = await browser.newPage();
 await page.route("http://127.0.0.1:19747/**", route => {
  if (new URL(route.request().url()).pathname === "/color.js") {
   return route.fulfill({ contentType: "text/javascript", body: module });
  }
  return route.fulfill({ contentType: "text/html", body: `<!doctype html>
   <style>:root{--panel:#ffffff;--foreground:#154862;--accent:rgb(24,92,159)}
   :root.dark{--panel:#242628;--foreground:#c0dcfd;--accent:#78a9c5}</style><main></main>` });
 });
 await page.goto("http://127.0.0.1:19747/");
 const result = await page.evaluate(async () => {
  const { resolveColorHex, resolveColorHexes, clearColorResolveCache } = await import("/color.js");
  const refs = ["#abc", "var(--accent)", "var(--panel)", "color-mix(in oklab, var(--foreground) 45%, var(--panel))",
   "var(--accent)", "var(--missing)", "var(--missing, rgb(41, 52, 63))", "rebeccapurple"];
  const root = document.documentElement;
  const clean = root.childElementCount;
  const append = Node.prototype.appendChild;
  let writes = 0;
  Node.prototype.appendChild = function <T extends Node>(child: T): T {
   if (this === root) writes++;
   return append.call(this, child) as T;
  };
  try {
   return [false, true].map(dark => {
    root.classList.toggle("dark", dark);
    clearColorResolveCache();
    writes = 0;
    const scalar = refs.map(ref => resolveColorHex(ref));
    const scalarWrites = writes;
    clearColorResolveCache();
    writes = 0;
    const batch = resolveColorHexes(refs);
    const batchWrites = writes;
    const cached = resolveColorHexes(refs);
    const cachedWrites = writes - batchWrites;
    return { scalar, batch, cached, scalarWrites, batchWrites, cachedWrites, cleaned: root.childElementCount === clean };
   });
  } finally { Node.prototype.appendChild = append; }
 });
 for (const sample of result) {
  assert.deepEqual(sample.batch, sample.scalar);
  assert.deepEqual(sample.cached, sample.batch);
  assert.equal(sample.batchWrites, 1);
  assert.equal(sample.scalarWrites, 6);
  assert.equal(sample.cachedWrites, 0);
  assert.ok(sample.cleaned);
  assert.equal(sample.batch[0], "#aabbcc");
  assert.equal(sample.batch[6], "#29343f");
  assert.equal(sample.batch[7], "#663399");
 }
 assert.equal(result[0]!.batch[1], "#185c9f");
 assert.equal(result[1]!.batch[1], "#78a9c5");
 assert.notEqual(result[0]!.batch[3], result[1]!.batch[3]);
 console.log(JSON.stringify(result));
} finally { await browser.close(); }
