import { chromium } from "playwright";
import { deepStrictEqual } from "node:assert";
import { readFile } from "node:fs/promises";

const script = Bun.file(new URL("./🗑️generated/textured-mesh-browser.js", import.meta.url));
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    if (new URL(request.url).pathname === "/fixture.js") return new Response(script, { headers: { "content-type": "text/javascript" } });
    return new Response('<script type="module" src="/fixture.js"></script>', { headers: { "content-type": "text/html" } });
  },
});
let browser;
try {
  browser = await chromium.launch({ channel: "chrome", headless: true });
  const page = await browser.newPage();
  const errors: Error[] = [];
  page.on("pageerror", error => errors.push(error));
  await page.goto(server.url.href);
  await page.waitForFunction(() => "exportFixture" in globalThis, undefined, { timeout: 5000 });
  const sampled = await page.evaluate(() => (globalThis as typeof globalThis & { exportFixture: () => Promise<number[]> }).exportFixture());
  const neutral = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🧊️mesh-parts/🧪️tests/png-texture.json", import.meta.url), "utf8"));
  deepStrictEqual(sampled, neutral.pixels);
  deepStrictEqual(errors, []);
  console.log(JSON.stringify({ sampled, nativeBitmap: true, pageErrors: errors.length }));
} finally {
  await browser?.close();
  server.stop(true);
}
