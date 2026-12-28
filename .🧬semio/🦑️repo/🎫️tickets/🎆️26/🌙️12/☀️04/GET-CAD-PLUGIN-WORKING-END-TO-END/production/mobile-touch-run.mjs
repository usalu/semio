/** 📱️ Exercises primary CAD controls with a phone-size touch viewport. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { close, session } from "./checks-lib.mjs";
const { serveStaticSite } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts"));
const checkout = process.argv[2];
const { server, origin } = await serveStaticSite(checkout);
const s = await session(new URL("/?plugin=cad&role=editor&example=default", origin).href, undefined, {
  viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, locale: "en-US",
});
try {
  const { page } = s;
  await s.open();
  const shape = page.locator("#cad-play-shape");
  const host = shape.locator(".semio-world-3d-host");
  const viewport = await host.evaluate(element => {
    const rect = element.getBoundingClientRect();
    return { width: rect.width, height: rect.height, visibleWidth: Math.min(rect.right, innerWidth) - Math.max(rect.left, 0), screenWidth: innerWidth, screenHeight: innerHeight, touch: navigator.maxTouchPoints };
  });
  assert.equal(viewport.screenWidth, 390, "The page honors the small-screen viewport");
  assert.ok(viewport.touch > 0 && viewport.visibleWidth >= 200 && viewport.height >= 120, JSON.stringify(viewport));
  assert.ok((await s.count()) > 0, "The example draws real model geometry");
  const actions = shape.locator('[data-slot="window-engagement-overlay"]');
  await actions.locator('[data-slot="window-pane-chrome-toggle"]').first().tap();
  const line = actions.locator('[data-slot="window-action-pane"] [title="Line"]').first();
  await line.tap();
  const input = shape.locator('[data-slot="window-interaction-line"] input');
  await input.waitFor({ state: "visible", timeout: 10000 });
  assert.ok(await input.evaluate(element => {
    const rect = element.getBoundingClientRect();
    return rect.width >= 24 && rect.height >= 24 && rect.right <= innerWidth && rect.left >= 0;
  }), "The active input offers a usable touch target inside the viewport");
  assert.equal(await shape.locator('[data-slot="window-search-overlay"]').count(), 0);
  assert.deepEqual(s.logs.filter(message => /^pageerror|page crashed/.test(message)), []);
  console.log(JSON.stringify({ viewport, action: "Line", objects: await s.count(), surface: "interaction" }));
} catch (error) {
  console.error(JSON.stringify({ visible: (await s.page.locator("body").innerText({ timeout: 2000 }).catch(() => "")).slice(0, 1000), logs: s.logs.slice(-20) }));
  throw error;
} finally {
  await s.close();
  await close();
  server.closeAllConnections();
  await new Promise(done => server.close(done));
}
