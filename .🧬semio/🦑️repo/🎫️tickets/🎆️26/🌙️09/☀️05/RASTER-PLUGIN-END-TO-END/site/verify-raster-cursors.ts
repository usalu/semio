/** 🖱️ Verifies every cursor referenced by packed CSS over the static preview host. */
import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const folder = resolve(process.argv[2]!);
const assets = join(folder, "assets");
const cssFiles = (await readdir(assets)).filter(name => name.endsWith(".css"));
const urls = new Set<string>();
for (const name of cssFiles) {
  const css = await readFile(join(assets, name), "utf8");
  for (const match of css.matchAll(/url\(\s*["']?(\/🖼️assets\/👆️cursor\/[^"'()\s]+[.]svg)["']?\s*\)/gu)) urls.add(match[1]!);
}
assert.ok(urls.size > 0, "The packed CSS must reference the cursor collection");
const { origin, server } = await serveStaticSite(folder);
try {
  for (const path of urls) {
    const response = await fetch(new URL(path, origin));
    assert.equal(response.status, 200, path);
    assert.match(response.headers.get("content-type") ?? "", /^image\/svg[+]xml(?:;|$)/u, path);
    assert.deepEqual(Buffer.from(await response.arrayBuffer()), await readFile(join(folder, path.slice(1))), path);
  }
  console.log(`Verified ${urls.size} root-absolute cursor URLs over HTTP from ${cssFiles.length} packed stylesheets.`);
} finally {
  server.closeAllConnections();
  server.close();
}
