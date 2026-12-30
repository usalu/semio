/** 🪶️ Removes the name custom section of one engine module with the repository's own stripper and prints both digests. */
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [frozen, ...files] = process.argv.slice(2);
const { stripWasmDebugSectionsV1 } = await import(join(frozen!, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️strip-debug/🟦️.ts"));
for (const file of files) {
  const before = readFileSync(file), after = stripWasmDebugSectionsV1(before, true);
  writeFileSync(file, after);
  const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
  console.log(`${before.byteLength} ${digest(before)} -> ${after.byteLength} ${digest(after)} ${file}`);
}
