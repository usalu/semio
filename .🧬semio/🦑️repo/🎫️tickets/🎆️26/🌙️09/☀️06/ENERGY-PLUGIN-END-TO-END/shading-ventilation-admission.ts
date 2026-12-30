import Parser from "web-tree-sitter";
import {fileURLToPath} from "node:url";
import {readFile} from "node:fs/promises";
import {resolve, dirname} from "node:path";
import {createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = resolve("."), patch = await Bun.file(new URL("./shading-ventilation-isolated-draft.patch", import.meta.url)).text();
const lines = patch.split("\n"), overlay = new Map<string, Uint8Array>();
let i = 0;
while (i < lines.length && lines[i]!.startsWith("--- ")) {
  const old = lines[i++]!.slice(4), destination = lines[i++]!.slice(6), path = resolve(root, destination);
  const source = old === "/dev/null" ? [] : (await readFile(path, "utf8")).split("\n");
  if (source.at(-1) === "") source.pop();
  const result: string[] = []; let cursor = 0;
  while (i < lines.length && lines[i]!.startsWith("@@ ")) {
    const match = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/u.exec(lines[i++]!);
    if (!match) throw Error("bad hunk");
    const start = Number(match[1]) - (old === "/dev/null" ? 0 : 1);
    result.push(...source.slice(cursor, start)); cursor = start;
    while (i < lines.length && !lines[i]!.startsWith("@@ ") && !lines[i]!.startsWith("--- ")) {
      const line = lines[i++]!; if (!line) break;
      const marker = line[0], content = line.slice(1);
      if (marker === " " || marker === "-") {if (source[cursor++] !== content) throw Error(`patch preimage changed: ${path}`);}
      if (marker === " " || marker === "+") result.push(content);
    }
  }
  result.push(...source.slice(cursor));
  overlay.set(path, new TextEncoder().encode(result.join("\n") + "\n"));
}
if (overlay.size !== 12) throw Error(`Expected twelve patch files, got ${overlay.size}`);
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for (const [path, bytes] of overlay) {
  if (!path.endsWith(".rs")) continue;
  const tree = parser.parse(new TextDecoder().decode(bytes));
  if (tree.rootNode.hasError()) throw Error(`Rust syntax error in ${path}`);
}
console.log(`Parsed ${[...overlay.keys()].filter(path => path.endsWith(".rs")).length} Rust overlay files`);
const base = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io";
for (const part of ["📤️export", "📥️import"]) {
const owner = resolve(base, part), manifestDirectory = resolve(owner, "📦️packages/🦀️rust");
for (const test of [false, true]) {
  const cfg = ["target_arch=aarch64", "target_os=macos", "target_family=unix", "target_vendor=apple", "unix", "target_pointer_width=64", "target_endian=little", "panic=abort", ...["8", "16", "32", "64", "ptr"].map(n => "target_has_atomic=" + n), ...(test ? ["test", "debug_assertions"] : [])];
  const inputs = await readRustSourceClosureV1([resolve(owner, "🦀️.rs")], root, cfg, async path => {
    if (overlay.has(path)) return overlay.get(path)!;
    try {return await readFile(path);} catch (error) {if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error;}
  }, {manifestDirectory, generated(){}, compilerGenerated(){}}, createRustSourceAnalysisV1(), false);
  const counts = rustSourceCountsV1(inputs);
  console.log(JSON.stringify({part, test, counts}));
  if (counts.bytes > 262144 || counts.files > 256 || counts.lines > 4000) throw Error("default source boundary exceeded");
}

}

for (const [target, relative] of [["ventilation-interchange", "💨️ventilation"], ["shading-interchange", "🔆️shading-interchange"]]) {
const testRoot = resolve(base, "📥️import/🧪️tests", relative, "🦀️.rs");
const inputs = await readRustSourceClosureV1([testRoot], root, ["test", "debug_assertions", "target_arch=aarch64", "target_os=macos", "target_family=unix", "unix", "target_pointer_width=64"], async path => {
  if (overlay.has(path)) return overlay.get(path)!;
  try {return await readFile(path);} catch (error) {if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error;}
}, {manifestDirectory: resolve(base, "📥️import/📦️packages/🦀️rust"), generated(){}, compilerGenerated(){}}, createRustSourceAnalysisV1(), false);
const counts = rustSourceCountsV1(inputs);
console.log(JSON.stringify({target, counts}));
if (counts.bytes > 262144 || counts.files > 256 || counts.lines > 4000) throw Error("integration target source boundary exceeded");
}
