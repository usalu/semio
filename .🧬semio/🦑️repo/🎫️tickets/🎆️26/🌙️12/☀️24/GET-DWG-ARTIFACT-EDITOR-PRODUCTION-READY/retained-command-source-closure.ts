import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { readFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";
const root = resolve(process.argv[2] ?? ".");
const manifest = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🧱️owner/📦️packages/🦀️rust/Cargo.toml");
const entry = resolve(dirname(manifest), "../../🦀️.rs");
for (const cfg of [[], ["feature=artifact-app-testing"]]) {
  const inputs = await readRustSourceClosureV1([entry], root, cfg, async path => {
    try { return await readFile(path); } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
      throw error;
    }
  }, { manifestDirectory: dirname(manifest), generated: () => undefined });
  console.log(JSON.stringify({ cfg, counts: rustSourceCountsV1(inputs), inputs: inputs.map(input => ({ path: input.path, bytes: input.bytes })) }));
}
