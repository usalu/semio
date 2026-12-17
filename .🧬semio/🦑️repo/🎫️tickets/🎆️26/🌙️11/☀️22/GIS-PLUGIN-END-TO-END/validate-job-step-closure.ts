import { manifestClosureV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts";
import { resolve } from "node:path";
const root = process.cwd();
const owner = resolve(root, "🧰️framework/🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust");
const closure = manifestClosureV1(root, [owner], { scope: "package" });
console.log(JSON.stringify({ crates: closure.crates.length, unsupported: closure.unsupported }));
