import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";

const stage = process.argv[2];
if (!/^[a-z0-9][a-z0-9-]{0,15}$/u.test(stage ?? "")) throw new Error("Provide one compact batch name");
const ticket = fileURLToPath(new URL(".", import.meta.url));
const root = join(ticket, "🗑️generated", stage);
const names = readdirSync(root).sort();
if (names.length === 0 || names.some(name => !/^[0-9]{2}$/u.test(name))) throw new Error("Expected numbered stage parts");
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));

const problems = [];
let checked = 0;
for (const part of names) {
  const directory = join(root, part);
  const descriptor = JSON.parse(readFileSync(join(directory, "stage.json"), "utf8"));
  for (const [path, digest] of Object.entries(descriptor.objects)) {
    if (!path.endsWith(".rs")) continue;
    if (typeof digest !== "string" || !/^[a-f0-9]{64}$/u.test(digest)) throw new Error("Invalid stage object pin");
    const bytes = readFileSync(join(directory, "objects", digest));
    if (Bun.SHA256.hash(bytes, "hex") !== digest) throw new Error("Stage object changed " + path);
    const tree = parser.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
    const visit = [tree.rootNode];
    const markers = [];
    while (visit.length && markers.length < 8) {
      const node = visit.pop();
      if (node.type === "ERROR" || node.isMissing()) {
        markers.push({ row: node.startPosition.row + 1, col: node.startPosition.column + 1, kind: node.type, fragment: node.text.slice(0, 60).replace(/\s+/gu, " ") });
      } else if (node.hasError()) {
        visit.push(...node.children.reverse());
      }
    }
    if (markers.length) problems.push({ path, markers });
    checked += 1;
    tree.delete();
  }
}
parser.delete();
console.log(JSON.stringify({ checked, problemCount: problems.length, problems: problems.slice(0, 20) }, null, 2));
process.exitCode = problems.length ? 1 : 0;
