import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const { selectRustSourceV1 } = await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));

for (const path of process.argv.slice(2)) selectRustSourceV1(readFileSync(resolve(path), "utf8"), [], path);
console.log("Rust source admission parser accepted the supplied files");
