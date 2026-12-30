import assert from "node:assert/strict";
import { chromium } from "playwright";

const build = await Bun.build({ entrypoints: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🌤️view-environment/🟦️.ts"], target: "browser", format: "esm" });
assert.ok(build.success, String(build.logs));

const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    if (new URL(request.url).pathname === "/module.js") {
      return new Response(build.outputs[0], { headers: { "content-type": "text/javascript" } });
    }
    const script = `import { worldWebglAvailable, worldCanvasMessage } from "/module.js";
      const available = worldWebglAvailable();
      window.result = { available, cached: worldWebglAvailable(), description: worldCanvasMessage("unavailable", document.documentElement.lang) };`;
    const locale = new URL(request.url).pathname === "/de" ? "de" : "en";
    return new Response(`<!doctype html><html lang="${locale}"><script type="module">${script}</script>`, {
      headers: { "content-type": "text/html" },
    });
  },
});

try {
  const cases = [
    { args: ["--disable-webgl"], available: false },
    { args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"], available: true },
  ];
  for (const test of cases) {
    const browser = await chromium.launch({ channel: "chrome", headless: true, args: test.args });
    try {
      for (const locale of ["en", "de"]) {
        const page = await browser.newPage();
        await page.goto(new URL(locale, server.url).href);
        const result = await page.waitForFunction(() => Reflect.get(window, "result")).then(handle => handle.jsonValue());
        assert.equal(result.available, test.available, JSON.stringify(result));
        assert.equal(result.cached, test.available);
        assert.match(result.description, locale === "de" ? /3D-Ansicht nicht verfügbar.*WebGL 2/ : /3D view unavailable.*WebGL 2/);
        await page.close();
        console.log(JSON.stringify({ locale, ...result }));
      }
    } finally {
      await browser.close();
    }
  }
} finally {
  await server.stop(true);
}
