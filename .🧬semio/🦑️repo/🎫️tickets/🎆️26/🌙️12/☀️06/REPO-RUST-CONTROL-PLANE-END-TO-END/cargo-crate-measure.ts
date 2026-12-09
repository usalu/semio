import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { measureRustCrate } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️authoring/📦️crate-tree/🗺️plan/📏️measure/🟦️.ts";

const root = resolve(import.meta.dirname, "../../../../../../..");
const rows: string[] = [];
let worst = 0;
for (const manifest of process.argv.slice(2)) {
  const absolute = resolve(root, manifest);
  const text = readFileSync(absolute, "utf8");
  const name = /^name\s*=\s*"([^"]+)"/mu.exec(text)?.[1] ?? manifest;
  const library = /^\[lib\][^[]*?path\s*=\s*"([^"]+)"/mu.exec(text)?.[1] ?? "src/lib.rs";
  const entry = resolve(dirname(absolute), library);
  for (const withTest of [false, true]) {
    let measure;
    try { measure = await measureRustCrate(root, entry, withTest, new Map(), dirname(absolute)); } catch (error) { rows.push(`${name}\t${withTest ? "test" : "lib"}\tREFUSED\t${String((error as Error).message).slice(0, 160)}`); continue; }
    worst = Math.max(worst, measure.bytes);
    if (process.env.MEASURE_FILES === "1") for (const [path, entry] of measure.entries) rows.push(`  ${withTest ? "test" : "lib"}\t${entry.bytes}\t${entry.lines}\t${path.split("/").slice(-4).join("/")}`);
    rows.push(`${name}\t${withTest ? "test" : "lib"}\tfiles=${measure.files}\tbytes=${measure.bytes}\tlines=${measure.lines}\tembedded=${measure.embedded}`);
  }
}
console.log(rows.join("\n"));
console.log(`worst-bytes\t${worst}`);
