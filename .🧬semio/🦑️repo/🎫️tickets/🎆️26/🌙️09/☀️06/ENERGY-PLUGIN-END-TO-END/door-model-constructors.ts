/** 🧰️ Inventories full Energy Model literals that must construct the canonical door collection. */
import Parser from "web-tree-sitter";
import {fileURLToPath} from "node:url";

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
const scan = Bun.spawnSync(["rg", "-l", "-g", "*.rs", String.raw`\bModel\s*\{`, "✏️s/🔌️plugins/🔋️energy"]);
if (scan.exitCode !== 0) throw Error(scan.stderr.toString());
let modelLiterals = 0;
const fullModels: string[] = [];
const missing: string[] = [];
for (const path of scan.stdout.toString().trim().split("\n")) {
  const tree = parser.parse(await Bun.file(path).text());
  for (const expression of tree.rootNode.descendantsOfType("struct_expression")) {
    if (expression.childForFieldName("name")?.text.split("::").at(-1) !== "Model") continue;
    modelLiterals++;
    const fields = expression.childForFieldName("body")?.namedChildren ?? [];
    if (fields.some(field => field.type === "base_field_initializer")) continue;
    const names = new Set(fields.map(field => field.childForFieldName("field")?.text ?? field.namedChild(0)?.text ?? field.text));
    if (!["site", "zones", "surfaces", "fenestrations", "materials", "schedules"].every(name => names.has(name))) continue;
    const location = path + ":" + (expression.startPosition.row + 1);
    fullModels.push(location);
    if (!names.has("doors")) missing.push(location);
  }
  tree.delete();
}
console.log(JSON.stringify({scanned: scan.stdout.toString().trim().split("\n").length, modelLiterals, fullModels, missing}));
if (!modelLiterals || missing.length) process.exitCode = 1;
