import assert from "node:assert/strict";
import { join } from "node:path";
import replay from "./browser-archive-fencing.json";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { browserLaunchOptionsV1, launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const bundled = await Bun.build({
  entrypoints: [join(import.meta.dir, "browser-archive-chromium-page.ts")],
  target: "browser",
  format: "esm",
});
assert.ok(bundled.success && bundled.outputs.length === 1);
const body = await bundled.outputs[0]!.text();
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  routes: {
    "/": () => new Response("<!doctype html><title>BIM archive test</title>", { headers: { "Content-Type": "text/html" } }),
    "/archive.js": () => new Response(body, { headers: { "Content-Type": "text/javascript" } }),
  },
});
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(process.cwd());
try {
  const browser = await launchBrowserV1(browserLaunchOptionsV1());
  try {
    const context = await browser.newContext();
    const [pageA, pageB] = await Promise.all([context.newPage(), context.newPage()]);
    const tabs = new Map([["a", pageA], ["b", pageB]]);
    await Promise.all([...tabs.values()].map(page => page.goto(server.url.href)));
    for (const [tab, operation, status, value] of replay.steps) {
      const observed = await tabs.get(String(tab))!.evaluate(async ({ id, method, content }) => {
        const { archive } = await import("/archive.js");
        return archive.apply(id, method, content);
      }, { id: replay.document, method: String(operation), content: String(value) });
      assert.equal(observed.status, status);
      assert.equal(observed.body, operation === "read" ? value : "");
      assert.equal(observed.refusal, status === 423 ? "follower" : status === 409 ? "conflict" : null);
    }
    await pageA.reload();
    const durable = await pageA.evaluate(async id => {
      const { archive } = await import("/archive.js");
      return archive.checkpoints(id);
    }, replay.document);
    assert.deepEqual(durable, { revision: 2, current: replay.history[1], previous: replay.history[0] });
    console.log(JSON.stringify({ engine: browser.version(), steps: replay.steps.length, durable }));
    await context.close();
  } finally {
    await browser.close();
  }
} finally {
  await server.stop(true);
}
