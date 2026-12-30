/** 🖼️ Reproduces a stale Layout card proxy from two independently decoded PNGs. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { createRequire } from "node:module";
const { createCanvas, loadImage } = createRequire(import.meta.url)("@napi-rs/canvas");
const law = JSON.parse(await readFile(new URL("layout-card-proxy-source-alias.json", import.meta.url), "utf8"));
const cards = await readFile(join("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor", "⚙️engine/🎬️scene/🃏️cards/🦀️.rs"), "utf8");

const sample = async url => {
  const image = await loadImage(Buffer.from(url.slice(url.indexOf(",") + 1), "base64"));
  assert.deepEqual([image.width, image.height], law.dimensions);
  const context = createCanvas(image.width, image.height).getContext("2d");
  context.drawImage(image, 0, 0);
  return [...context.getImageData(...law.sample, 1, 1).data];
};
for (const row of law.cases) assert.deepEqual(await sample(row.dataUrl), row.pixel);
assert.notEqual(law.cases[0].dataUrl, law.cases[1].dataUrl);
assert.notDeepEqual(law.cases[0].pixel, law.cases[1].pixel);
const key = (original, url) => JSON.stringify([original, Buffer.byteLength(url), Buffer.from(url).subarray(-law.legacySuffixBytes).toString("ascii")]);
for (const original of [law.sameOriginal, ""]) {
  const pool = new Map();
  const admit = row => {
    const identity = key(original, row.dataUrl);
    if (!pool.has(identity)) pool.set(identity, row.dataUrl);
    return pool.get(identity);
  };
  assert.equal(key(original, law.cases[0].dataUrl), key(original, law.cases[1].dataUrl));
  assert.deepEqual(await sample(admit(law.cases[0])), law.cases[0].pixel);
  const stale = await sample(admit(law.cases[1]));
  assert.deepEqual(stale, law.cases[0].pixel);
  assert.notDeepEqual(stale, law.cases[1].pixel);
}

const detached = new Map();
const detachedId = url => {
  if (!detached.has(url)) detached.set(url, detached.size + 1);
  return detached.get(url);
};
const [a, b] = law.cases;
assert.notEqual(detachedId(a.dataUrl), detachedId(b.dataUrl));
assert.equal(detachedId(b.dataUrl), detachedId(b.dataUrl));
const scopes = new Map();
const assigned = (scope, row) => {
  const identity = JSON.stringify([scope.instance, scope.document, scope.generation, scope.revision, row]);
  if (!scopes.has(identity)) scopes.set(identity, scopes.size + 1);
  return scopes.get(identity);
};
const stable = { instance: 1, document: "example", generation: 1, revision: Array(32).fill(0) };
const updated = { ...stable, generation: 2 };
assert.equal(assigned(stable, 0), assigned({ ...stable }, 0));
assert.notEqual(assigned(stable, 0), assigned(stable, 1));
assert.notEqual(assigned(stable, 0), assigned(updated, 0));
assert.deepEqual(await sample(a.dataUrl), a.pixel);
assert.deepEqual(await sample(b.dataUrl), b.pixel);

assert.ok(cards.includes("view.committed_render_operation()?"));
assert.ok(cards.includes("snapshot.as_ref(), view.snapshot"));
assert.ok(cards.includes("revision: operation.canonical_base_revision"));
assert.ok(cards.includes("self.generation == source.generation"));
assert.ok(cards.includes("*owned.links.entry(link).or_insert_with(next_asset_id)"));
assert.ok(cards.includes("let candidate = fingerprint(url.bytes());"));
assert.ok(cards.includes("entry.url.as_str() == url"));
assert.ok(cards.includes("DisplayCardAsset::Pinned { snapshot: ArcLease::new(Arc::clone(source.snapshot)), link: index }"));
assert.ok(cards.includes("CardKey::preview(&self.kind, &self.content, self.asset_hash"));
assert.ok(cards.includes("CardKey::exact(&self.kind, &self.content, self.asset_hash"));
assert.ok(cards.includes("canvas::picture_original_layers"));
assert.ok(!cards.includes("Arc::downgrade"));
console.log("Skia reproduced the legacy stale pixel and verified distinct proxy pixels under exact detached and scoped identities");

