import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { publishStaticSiteV1, staticSiteMetadataV1, STATIC_SITE_IMAGE } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/📦️publication/🟦️.ts";

const sourceMeta = "✏️s/🧑‍💻dev/🌐️sites/🔣️.json";
const meta = staticSiteMetadataV1(JSON.parse(await readFile(sourceMeta, "utf8")), "sourcing");
assert.ok(meta?.image);
const image = await readFile(meta.image.source);
const generated = resolve(import.meta.dir, "🗑️generated");
const fixture = await mkdtemp(join(generated, "sourcing-share-"));
try {
  const dist = join(fixture, "dist");
  const target = join(fixture, "site");
  await mkdir(dist);
  await writeFile(join(dist, "index.html"), '<html lang="en"><head><title>Sourcing</title></head><body><script type="module" src="./entry.js"></script></body></html>');
  await writeFile(join(dist, "entry.js"), 'document.body.dataset.ready = "fixture";');
  const manifest = await publishStaticSiteV1(dist, target, { metadata: meta, supplements: new Map([[STATIC_SITE_IMAGE, image]]) });
  const published = await readFile(join(target, STATIC_SITE_IMAGE));
  const html = await readFile(join(target, "index.html"), "utf8");
  const expected = createHash("sha256").update(image).digest("hex");
  assert.deepEqual(published, image);
  const asset = manifest.files.find(file => file.path === STATIC_SITE_IMAGE);
  assert.equal(asset?.sha256, expected);
  assert.equal(asset?.bytes, image.length);
  assert.ok(html.includes('property="og:image" content="https://sourcing.semio-tech.com/share/preview.png"'));
  console.log(JSON.stringify({fixturePublished:true,path:STATIC_SITE_IMAGE,bytes:image.length,digest:expected}));
} finally {
  await rm(fixture, { recursive: true, force: true });
}
