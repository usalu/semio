import Ajv from "ajv";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const root = resolve(process.argv[2] ?? workspace);
const rewriting = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting";
const subset = "🏅️standards/🔖️1/🪆️subsets/✳️any";
const base = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source";
const { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } = await import(pathToFileURL(join(workspace, base, "🟦️.ts")).href);
const { cargoSourceBoundaryExcessV1 } = await import(pathToFileURL(join(workspace, base, "🎟️admission/🟦️.ts")).href);
const cfg = ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"'];
const policy = { maxSourceFiles: 32, maxSourceBytes: 262144, maxActiveLines: 4000 };
const properties = Object.fromEntries(Object.entries({ files: policy.maxSourceFiles, bytes: policy.maxSourceBytes, lines: policy.maxActiveLines })
  .map(([name, maximum]) => [name, { type: "integer", minimum: 1, maximum }]));
const accepts = new Ajv().compile({ type: "object", properties, additionalProperties: false, required: Object.keys(properties) });
const owners = process.argv.includes("--baseline") ? ["✏️editor"] : ["✏️editor", "✏️editor/🧩️support", "👁️viewer", "🧬️schema/🧬️mutations"];
for (const owner of owners) {
  const entry = join(root, rewriting, subset, owner, "📦️packages/🦀️rust/🦀️.rs");
  const files = await readRustSourceClosureV1([entry], root, cfg, async (path: string) => {
    try {
      return await readFile(path);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
      throw error;
    }
  }, { manifestDirectory: dirname(entry), generated: () => undefined }, createRustSourceAnalysisV1());
  const { files: fileCount, bytes, lines } = rustSourceCountsV1(files);
  const counts = { files: fileCount, bytes, lines };
  const excess = cargoSourceBoundaryExcessV1(policy, counts);
  const expected = accepts(counts);
  if (expected !== (excess.length === 0)) throw new Error("Independent boundary validator disagrees");
  console.log(JSON.stringify({ owner, ...counts, excess }));
  if (!expected) process.exitCode = 1;
}
