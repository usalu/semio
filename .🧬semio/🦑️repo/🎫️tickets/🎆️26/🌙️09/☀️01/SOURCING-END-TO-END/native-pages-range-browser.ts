import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { chromium } from "playwright";
import { publishStaticSiteV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/📦️publication/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/📦️publication/🧫️fixtures/media-ranges.json";

const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "range-browser-"));
try {
  const dist = join(folder, "dist"), out = join(folder, "out");
  await mkdir(dist);
  await mkdir(out);
  await writeFile(join(dist, "index.html"), "<!doctype html><html><head><title>Media fixture</title></head><body></body></html>");
  await writeFile(join(dist, fixture.file), fixture.body);
  const manifest = await publishStaticSiteV1(dist, out);
  const files = new Set(manifest.files.map(row => row.path));
  let transfers = 0;
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch(request) {
      const file = new URL(request.url).pathname.slice(1) || "index.html";
      if (!files.has(file)) return new Response(null, { status: 404 });
      if (file === fixture.file) transfers++;
      return new Response(Bun.file(join(out, file)));
    },
  });
  const browser = await chromium.launch();
  try {
    const context = await browser.newContext();
    const page = await context.newPage();
    await page.goto(server.url.href);
    await page.waitForFunction(() => navigator.serviceWorker.controller !== null);
    for (const [index, row] of fixture.requests.entries()) {
      if (index === 1) await context.setOffline(true);
      const response = await page.evaluate(async ({ path, range, ifRange }) => {
        const headers = { Range: range, ...(ifRange ? { "If-Range": ifRange } : {}) };
        const answer = await fetch(path, { headers });
        return { status: answer.status, range: answer.headers.get("content-range"), body: await answer.text() };
      }, { path: "/" + fixture.file, range: row.range, ifRange: "ifRange" in row ? row.ifRange : undefined });
      assert.equal(response.status, row.status, row.range);
      if ("first" in row && "last" in row) {
        assert.equal(response.range, `bytes ${row.first}-${row.last}/${fixture.body.length}`);
        assert.equal(response.body, fixture.body.slice(row.first, row.last + 1));
      } else {
        assert.equal(response.body, row.status === 416 ? "" : fixture.body);
      }
    }
    assert.equal(transfers, 1);
    console.log(JSON.stringify({ cases: fixture.requests.length, offline: fixture.requests.length - 1, transfers, site: manifest.site }));
  } finally {
    await browser.close();
    await server.stop(true);
  }
} finally {
  await rm(folder, { recursive: true, force: true });
}
