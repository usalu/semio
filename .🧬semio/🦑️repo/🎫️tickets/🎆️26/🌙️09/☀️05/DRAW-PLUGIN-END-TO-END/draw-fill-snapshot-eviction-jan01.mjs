import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const root = process.cwd();
const fixture = JSON.parse(await readFile(new URL("./draw-fill-snapshot-eviction-jan01.json", import.meta.url), "utf8"));
const source = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🪣️fill/🟨️.js";
const { fillReleaseV1 } = await import(pathToFileURL(root + "/" + source));
const hash = text => createHash("sha256").update(text).digest("hex");
const files = fixture.files.map(path => ({ path, bytes: 1, sha256: hash(path) }));
const key = file => new URL("__semio/" + file.sha256 + "/" + file.bytes, "https://example.test/").href;
const stored = new Set(files.map(key));
const before = new Set(stored);
const evicted = key(files.find(file => file.path === fixture.evict));
let matches = 0, fetches = 0;
await fillReleaseV1({ files }, {
  base: "https://example.test/", lanes: 1,
  store: {
    match: async value => {
      matches++;
      const found = stored.has(value);
      if (value === key(files.find(file => file.path === fixture.evictAfter))) stored.delete(evicted);
      return found ? new Response("x") : undefined;
    },
    put: async (value, response) => { await response.arrayBuffer(); stored.add(value); },
  },
  fetchFile: async url => { fetches++; return new Response(new URL(url).pathname.slice(1)); },
});
assert.equal(matches, 2);
assert.equal(fetches, 1);
assert(stored.has(evicted));
assert(before.has(evicted));
assert(!new Set([...before].filter(value => value !== evicted)).has(evicted));
console.log("per-file check repairs eviction; an earlier keys-only snapshot would miss it");
