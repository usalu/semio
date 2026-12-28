import { readFile } from "node:fs/promises";
import { readRustSourceClosureV1, createRustSourceAnalysisV1, rustSourceCountsV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const manifest = new URL("../🗑️generated/site/release-source-mounts.json", import.meta.url);
const { root, targetOs, targetEnv, packages } = JSON.parse(await readFile(manifest, "utf-8"));
const cfg = ["target_arch=wasm32", "target_os=" + targetOs, "target_env=" + targetEnv, "target_family=wasm", "target_endian=little", "target_pointer_width=32"];
const result: unknown[] = [];
const largeClosures: unknown[] = [];
const analysis = createRustSourceAnalysisV1();
let sources = 0;
for (const item of packages) {
  try {
    const inputs = await readRustSourceClosureV1(
      [item.entry], root, [...cfg, ...item.features.map((feature: string) => "feature=" + feature)],
      async (path) => {
        try {
          return await readFile(path);
        } catch (error) {
          if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
          throw error;
        }
      },
      { manifestDirectory: item.directory, generated: () => undefined, compilerGenerated: () => {} },
      analysis, false,
    );
    sources += inputs.length;
    const counts = rustSourceCountsV1(inputs);
    if (counts.files > 32 || counts.bytes > 262144 || counts.lines > 4000) {
      largeClosures.push({ package: item.name, ...counts });
    }
  } catch (error) {
    const fault = error as Error & { key?: string; hints?: unknown; values?: unknown };
    result.push({ package: item.name, key: fault.key, message: fault.message, details: fault.values ?? fault.hints ?? Object.fromEntries(Object.entries(fault)) });
  }
}
console.log(JSON.stringify({ libraries: packages.length, sources, faults: result, aboveDefaultSourceCeiling: largeClosures }, null, 2));
