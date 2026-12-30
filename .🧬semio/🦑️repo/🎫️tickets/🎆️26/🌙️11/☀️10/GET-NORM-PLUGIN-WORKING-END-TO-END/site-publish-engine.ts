/** 📮️ site-publish-engine.ts <source owner> <wasm-bindgen out dir> | fonts <asset> | canvas: puts the package files of an engine, or the font asset, where the site's Vite build reads that engine's delivery. @see ./site-build.sh */
import { copyFileSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const tree = process.env.SITE_TREE ?? join(homedir(), "norms-web");
const engines = await import(join(tree, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts"));
const { repositoryCachePartitionRootDataV1 } = await import(join(tree, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts"));
const [owner, from] = process.argv.slice(2);
/** 🪪️ The ownership marker the distribution copier admits a directory by. */
const mark = (directory: string, by: string, files: readonly string[]): void => writeFileSync(join(directory, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: by, files }));
if (owner === "fonts") {
  const { fontAssetPublicationRootV1 } = await import(join(tree, "🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️publication/🟦️.ts"));
  const { FONT_ASSET, validateFontAsset } = await import(join(tree, "🧰️framework/🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔤️fonts/🟦️.ts"));
  const directory = fontAssetPublicationRootV1(repositoryCachePartitionRootDataV1(tree, "products"), "release");
  const count = validateFontAsset(readFileSync(from!));
  mkdirSync(directory, { recursive: true });
  copyFileSync(from!, join(directory, FONT_ASSET));
  const { fontsReadingSchema } = await import(join(tree, "🧰️framework/🛍️products/💻️os/📦️packages/🟦️typescript/🔨️modules/♾️infinite/🔤️fonts/👓️reading/🧬️schema/🟦️.ts"));
  mark(directory, fontsReadingSchema.definitions.Protocol.const.owner, [FONT_ASSET]);
  console.log(`[site-publish] ${count} fonts, ${statSync(join(directory, FONT_ASSET)).size} ${join(directory, FONT_ASSET)}`);
  process.exit(0);
}
if (owner === "canvas") {
  const { runtimeAssetStageTrees } = await import(join(tree, "🧰️framework/🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔌️runtime-assets/🚚️staging/🟦️.ts"));
  for (const staged of runtimeAssetStageTrees(repositoryCachePartitionRootDataV1(tree, "products"), "release")) {
    if (!staged.files.length) continue;
    mkdirSync(staged.root, { recursive: true });
    for (const file of staged.files) copyFileSync(join(tree, file.source), join(staged.root, file.name));
    mark(staged.root, staged.owner, staged.files.map((file: { name: string }) => file.name));
    console.log(`[site-publish] ${staged.files.length} files ${staged.destination}`);
  }
  process.exit(0);
}
const delivery = engines.frameworkOsEngineDeliveriesV1(repositoryCachePartitionRootDataV1(tree, "products"), { version: 1, mode: "release", facet: "renderer" }).find((row: { sourceOwner: string }) => row.sourceOwner === owner);
if (!delivery || !from) throw Error("usage: site-publish-engine.ts <engine source owner> <wasm-bindgen out dir>");
mkdirSync(delivery.root, { recursive: true });
for (const file of delivery.files) {
  copyFileSync(join(from, file), join(delivery.root, file));
  console.log(`[site-publish] ${statSync(join(delivery.root, file)).size} ${join(delivery.root, file)}`);
}
mark(delivery.root, delivery.request.owner, delivery.files);
