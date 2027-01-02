import { readFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = process.cwd();
const entry = resolve(root, "🧰️framework/🔨️modules/🕸️graph/🛂️manifest/🦀️.rs");
const manifest = resolve(root, "🧰️framework/🔨️modules/🕸️graph/🛂️manifest/📦️packages/🦀️rust");
const files = await readRustSourceClosureV1([entry], root, [], p => readFile(p).catch(() => null), { manifestDirectory: manifest, generated: () => undefined, compilerGenerated: () => undefined });
console.log(JSON.stringify({ counts: rustSourceCountsV1(files) }));
