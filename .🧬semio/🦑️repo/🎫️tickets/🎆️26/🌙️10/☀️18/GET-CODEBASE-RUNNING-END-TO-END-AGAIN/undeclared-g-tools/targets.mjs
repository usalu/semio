// undeclared-g targets: one JSON row per cached target of the wanted projects from the sealed generation (offline, read-only): executor, cwd, command, dependsOn, inputs. Streams; RSS guard 500 MB.
// usage: bun targets.mjs <out.jsonl> <projectRegex> [generationDir]
import {readFileSync, writeFileSync, appendFileSync} from "node:fs";
import {brotliDecompressSync} from "node:zlib";
const [out, projectRegex, generations = "/Users/ueli/Documents/semio/.cache/b/g/m/generations/"] = process.argv.slice(2);
const wanted = new RegExp(projectRegex, "u");
const cur = JSON.parse(readFileSync(generations + "current.json", "utf8"));
const manifest = JSON.parse(readFileSync(generations + "m/" + cur.manifest + ".json", "utf8"));
writeFileSync(out, "");
let count = 0;
for (const [name, row] of Object.entries(manifest.owners)) {
  if (row.kind !== "project" || !wanted.test(name)) continue;
  let fragment;
  try { fragment = JSON.parse(brotliDecompressSync(readFileSync(generations + "o/" + row.fragment + ".json.br")).toString("utf8")); } catch { continue; }
  for (const [target, definition] of Object.entries(fragment.node?.targets ?? {})) {
    if (!(definition.cache === true || (definition.cache && typeof definition.cache === "object"))) continue;
    appendFileSync(out, JSON.stringify({project: name, target, root: fragment.root, generation: cur.generation, executor: definition.executor, options: definition.options, dependsOn: definition.dependsOn, metadata: definition.metadata, outputs: definition.outputs}) + "\n");
    count++;
  }
  if (process.memoryUsage().rss > 500 * 1048576) { console.error("RSS above 500 MB"); process.exit(3); }
}
console.error(`${count} targets, generation ${cur.generation}`);
