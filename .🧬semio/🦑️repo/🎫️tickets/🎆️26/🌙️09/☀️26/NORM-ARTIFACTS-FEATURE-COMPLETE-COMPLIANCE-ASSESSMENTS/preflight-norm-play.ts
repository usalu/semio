/** 🧭 Check Play's local browser and published support paths without activating a lane. */
import { createRequire } from "node:module";
import { resolve, join } from "node:path";
import { readdir, stat } from "node:fs/promises";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const play = join(root, "🏢️semio-tech/🎡️play");
const require = createRequire(join(play, "package.json"));
process.env.PLAYWRIGHT_BROWSERS_PATH = join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = await import(pathToFileURL(require.resolve("playwright")).href);
const browser = await chromium.launch({ headless: true, args: ["--use-gl=angle", "--use-angle=swiftshader"] });
const page = await browser.newPage();
await page.setContent("<title>Semio preflight</title>");
if (await page.title() !== "Semio preflight") throw new Error("browser failed to render");
console.log("Playwright Chromium headless launched and rendered");
await browser.close();

const { playRuntimeAssetSources } = await import(pathToFileURL(join(play, "🔨️modules/🧩️runtime/📦️assets/🟦️.ts")).href);
for (const row of playRuntimeAssetSources(root, "prototype")) {
  if (!row.owner.startsWith("browser-support:") && !row.owner.startsWith("canvas:") && row.owner !== "infinite:fonts") continue;
  try {
    const info = await stat(row.root);
    console.log(row.owner, row.root, info.isDirectory() ? `${(await readdir(row.root)).length} entries` : `${info.size} bytes`);
  } catch { console.log(row.owner, row.root, "MISSING"); }
}

const { repositoryCachePartitionRootDataV1 } = await import("@semio-tech/repo-lib/storage");
const { frameworkOsEngineDeliveriesV1 } = await import(pathToFileURL(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts")).href);
for (const row of frameworkOsEngineDeliveriesV1(repositoryCachePartitionRootDataV1(root, "products"), {version:1,mode:"prototype",facet:"renderer"})) {
  const missing: string[] = [];
  for (const file of row.files) try { await stat(join(row.root, file)); } catch { missing.push(file); }
  console.log("engine", row.id, row.entrypoint, missing.length ? `missing ${missing.join(", ")}` : "all declared files present");
}
