import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const psd = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd";
const io = "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io";
const raster = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any";
const entries = [
  ["PSD codec", `${psd}/🦀️.rs`],
  ["PSD compression", `${psd}/${io}/🗜️compression/🦀️.rs`],
  ["PSD document plan", `${psd}/${io}/📥️decode/🧭️admission/🌳️document/🦀️.rs`],
  ["PSD document pixels", `${psd}/${io}/📥️decode/🧭️admission/🌳️document/🖼️pixels/🦀️.rs`],
  ["Raster format bridges", `${raster}/🚪️io/🏭️format-bridges/🦀️.rs`],
  ["Raster Photoshop bridge", `${raster}/🚪️io/🏭️format-bridges/🥞️psd/🦀️.rs`],
  ["Raster PSD admission", `${raster}/✏️editor/🎞️reserved-import/📂️file/🥞️editable/🦀️.rs`],
  ["Raster editor", `${raster}/✏️editor/🦀️.rs`],
] as const;
const platforms = [
  ["native", ['target_arch="aarch64"', 'target_os="macos"', 'target_family="unix"']],
  ["browser", ['target_arch="wasm32"', 'target_os="wasi"', 'target_family="wasm"']],
] as const;
const root = process.cwd();
const inputs = await Promise.allSettled(platforms.flatMap(([platform, cfg]) => entries.map(async ([name, entry]) => {
  const sources = await readRustSourceClosureV1([resolve(root, entry)], root, cfg, async path => {
    try { return await readFile(path); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
      throw error;
    }
  });
  const result = rustSourceCountsV1(sources);
  return { platform, name, ...result, fits: result.lines <= 4000 && result.bytes <= 262144 };
})));
for (const result of inputs) {
  if (result.status === "rejected") {
    console.error(String(result.reason));
    process.exitCode = 1;
  } else {
    console.log(JSON.stringify(result.value));
    if (!result.value.fits) process.exitCode = 1;
  }
}
