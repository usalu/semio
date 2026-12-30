import assert from "node:assert/strict";
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";

const build = await Bun.build({ entrypoints: [fileURLToPath(new URL("./resize-browser-entry.tsx", import.meta.url))], target: "browser", minify: true });
assert.ok(build.success, build.logs.join("\n"));
const style = ".absolute{position:absolute}.top-0{top:0}.bottom-0{bottom:0}.right-0{right:0}.w-single{width:3px}.touch-none{touch-action:none}";
const html = '<!doctype html><meta charset=utf-8><title>Resize witness</title><style>' + style + '</style><div id=app></div><script type=module src=/resize.js></script>';
const server = Bun.serve({ port: 0, hostname: "127.0.0.1", fetch(request) { return new URL(request.url).pathname === "/resize.js" ? new Response(build.outputs[0]) : new Response(html, { headers: { "content-type": "text/html; charset=utf-8" } }); } });
const browser = await chromium.launch();
try {
  const page = await browser.newPage();
  const faults: string[] = [];
  page.on("pageerror", error => faults.push(error.message));
  await page.goto(server.url.href);
  const handle = page.getByRole("separator", { name: "Details" });
  await handle.waitFor();
  const panel = page.getByRole("region", { name: "Details" });
  const point = await handle.boundingBox();
  assert.ok(point);
  await page.mouse.move(point.x + 1, point.y + 30);
  await page.mouse.down();
  assert.equal(await panel.getAttribute("data-active"), "true");
  await page.mouse.move(point.x + 51, point.y + 30, { steps: 4 });
  await page.mouse.up();
  await page.waitForFunction(() => document.getElementById("width")?.textContent === "370");
  assert.equal(await panel.getAttribute("data-active"), "false");
  assert.equal(await handle.getAttribute("aria-valuenow"), "370");
  await handle.press("Home");
  await page.waitForFunction(() => document.getElementById("width")?.textContent === "200");
  await handle.press("Shift+ArrowRight");
  await page.waitForFunction(() => document.getElementById("width")?.textContent === "224");
  assert.deepEqual(faults, []);
  console.log(JSON.stringify({ pointerWidth: 370, minimumWidth: 200, keyboardWidth: 224, faults }));
} finally {
  await browser.close();
  server.stop(true);
}
