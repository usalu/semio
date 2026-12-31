import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { inflateSync } from "node:zlib";

const base = new URL("http://127.0.0.1:6076/");
const root = process.argv[2];
const catalog = join(root, "🗂️catalog/🏠️houses");
const loaderFile = resolve(root, "🎯️targets/⚛️react/🔨️modules/📚️catalog/📦️documents/🧩️head/🟦️.ts");
const request = async (target) => {
  const url = new URL(target, base);
  assert.equal(url.origin, base.origin);
  const response = await fetch(url, { signal: AbortSignal.timeout(25000) });
  assert.equal(response.status, 200, url.pathname);
  return response;
};

const module = await (await request("/@fs" + loaderFile)).text();
const imports = [...module.matchAll(/\bimport\(["']([^"']+)["']\)/g)].map((match) => match[1]);
const names = readdirSync(catalog, { withFileTypes: true })
  .filter((entry) => entry.isDirectory() && entry.name.endsWith("-house"))
  .map(({ name }) => name).sort();
assert.equal(names.length, 8);
let volumes = 0;
for (const name of names) {
  const target = imports.find((url) => url.includes(`/${name}/`));
  assert.ok(target, name);
  const head = await (await request(target)).text();
  const match = head.match(/export const volumeUrls\s*=\s*(\{[^}]+\})\s*;/);
  assert.ok(match, name);
  const urls = JSON.parse(match[1]);
  assert.deepEqual(Object.keys(urls), ["50", "100", "200", "500"], name);
  const source = JSON.parse(readFileSync(join(catalog, name, "🔣️.json"), "utf8")).asset;
  for (const [scale, url] of Object.entries(urls)) {
    const part = await (await request(url)).json();
    assert.equal(part.denominator, Number(scale), name);
    assert.equal(part.codec, "deflate-base64", name);
    const decoded = JSON.parse(inflateSync(Buffer.from(part.data, "base64")).toString("utf8"));
    assert.deepEqual(decoded, source.volumes[scale], `${name} 1:${scale}`);
    volumes++;
  }
  console.log(name, "four live authored volumes match");
}
console.log(volumes, "volume responses validated");
