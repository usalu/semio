/** ⏱️ Times the React drawing exporter in Chromium for 10k and 100k triangles. */
import { join } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const built = await Bun.build({ entrypoints: [join(import.meta.dir, "react-drawing-benchmark-entry.ts")], target: "browser", minify: true, define: { "process.env.NODE_ENV": JSON.stringify("production") } });
if (!built.success) throw new AggregateError(built.logs, "build benchmark");
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: (request) => new URL(request.url).pathname === "/entry.js" ? new Response(built.outputs[0], { headers: { "content-type": "text/javascript" } }) : new Response("<!doctype html><meta charset=utf-8>", { headers: { "content-type": "text/html" } }) });
let browser;
try {
  const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
  browser = await chromium.launch({ ...browserLaunchOptionsV1(), channel: "chromium" });
  for (const triangles of [10_000, 100_000]) {
    for (const kind of ["sphere", "boxes"]) {
      const page = await browser.newPage();
      await page.goto(server.url.href);
      console.log(JSON.stringify(await page.evaluate(async ([kind, triangles]) => (await import("/entry.js")).measure(kind, triangles), [kind, triangles])));
      await page.close();
    }
  }
} finally {
  await browser?.close();
  await server.stop(true);
}
