import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

/** 📚️ Verifies an existing session against the complete current catalog publication. */
const root = resolve(process.argv[2] ?? ".");
const registry = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry";
const load = (path: string) => import(pathToFileURL(join(root, path)).href);
const { readRequiredCatalogProjectionV1 } = await load(`${registry}/📖️catalog-view/🟦️.ts`);
const { playgroundSessionPublicationV1 } = await load(`${registry}/🎮️playground/🧭️session/🟦️.ts`);
const { readArtifactPublicationManifestV1 } = await load("🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/📋️manifest/🟦️.ts");
const catalog = readRequiredCatalogProjectionV1(join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"));
const expected = playgroundSessionPublicationV1("raster", catalog);
const session = join(root, ".cache/b/p/m/browser/release/sessions/raster");
const manifest = await readArtifactPublicationManifestV1(session, { signal: new AbortController().signal });
assert.equal(manifest.owner, "playground-session:raster");
assert.deepEqual([...manifest.files].sort(), expected.map(file => file.path).sort());
for (const file of expected) assert.ok((await readFile(join(session, file.path))).equals(Buffer.from(file.text)), `Raster session differs from today's catalog in ${file.path}`);
console.log("The admitted Raster session matches all three current catalog-derived files byte for byte.");
