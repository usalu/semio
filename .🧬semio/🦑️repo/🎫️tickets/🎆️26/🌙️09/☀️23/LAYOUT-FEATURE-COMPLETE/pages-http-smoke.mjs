/** 🌍️ Verifies HTTP routes and boot module references in a static Pages candidate. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { parse } from "parse5";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const root = resolve(process.argv[2]);
const { files } = JSON.parse(await readFile(join(root, ".semio-site.json"), "utf8"));
const owned = new Set(files.map(({ path }) => "/" + path));
const { origin, server } = await serveStaticSite(root);

function moduleScripts(node, entries) {
  if (node.nodeName === "script") {
    const src = node.attrs?.find(attribute => attribute.name === "src")?.value;
    if (src) entries.push(new URL(src, origin));
  }
  for (const child of node.childNodes ?? []) moduleScripts(child, entries);
  if (node.content) moduleScripts(node.content, entries);
}

try {
  const document = await fetch(origin + "/?plugin=layout&example=demo");
  assert.ok(document.ok);
  assert.match(document.headers.get("content-type"), /^text\/html/u);
  const entries = [];
  moduleScripts(parse(await document.text()), entries);
  assert.ok(entries.length > 0, "The editor declares a boot script");
  for (const entry of entries) {
    assert.equal(entry.origin, origin);
    assert.ok(owned.has(decodeURIComponent(entry.pathname)));
  }
  for (const { path, bytes, sha256 } of files) {
    const url = origin + "/" + path.split("/").map(encodeURIComponent).join("/");
    const response = await fetch(url);
    assert.equal(response.status, 200, path);
    if (/\.m?js$/u.test(path)) assert.match(response.headers.get("content-type"), /^application\/javascript/u);
    if (path.endsWith(".wasm")) assert.equal(response.headers.get("content-type"), "application/wasm");
    const digest = createHash("sha256");
    let received = 0;
    for await (const chunk of response.body) {
      received += chunk.byteLength;
      assert.ok(received <= bytes, path);
      digest.update(chunk);
    }
    assert.equal(received, bytes, path);
    assert.equal(digest.digest("hex"), sha256, path);
  }
  console.log(JSON.stringify({ httpRoutes: files.length, bootScripts: entries.length }));
} finally {
  server.closeAllConnections();
  await new Promise(finish => server.close(finish));
}
