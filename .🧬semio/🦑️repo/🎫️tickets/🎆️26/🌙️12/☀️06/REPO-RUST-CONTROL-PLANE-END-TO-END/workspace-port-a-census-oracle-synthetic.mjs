import { writeFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { join, dirname } from "node:path";
import { tmpdir } from "node:os";
const R = "/Users/ueli/Documents/semio/";
const L = R + "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const { buildSemanticCensus, renderSemanticCensusJson, renderSemanticCensusMarkdown, renderSemanticDuplicatesJson, renderSemanticDuplicatesMarkdown } = await import(L + "🔍️discovery/🧩️semantic-census/🟦️.ts");
const taxonomyPath = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json";
const policyPath = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json";
const project = JSON.stringify({ name: "workspace", projectType: "application", sourceRoot: "", metadata: { semio: { taxonomy: taxonomyPath } } }, null, 2);
const dup = "export function shared(value: number): number {\n  const doubled = value * 2;\n  const tripled = value * 3;\n  return doubled + tripled + value;\n}\n";
const M = "🧰️framework/🛍️products/🧪️demo/🔨️modules/";
const cases = {
  empty: {},
  modules: {
    [M + "🔧️alpha/🟦️.ts"]: 'import { beta } from "../🔩️beta/🟦️.ts";\nexport function alpha(): string { return beta(); }\nexport const ALPHA = 1;\n',
    [M + "🔩️beta/🟦️.ts"]: "export function beta(): string { return 'b'; }\n",
    [M + "🔩️beta/🧪️tests/🟦️.ts"]: 'import { beta } from "../🟦️.ts";\nexport const t = beta();\n',
    [M + "🔧️alpha/🦀️.rs"]: "pub fn alpha() -> u8 { 1 }\n",
  },
  duplicates: {
    [M + "🔧️alpha/🟦️.ts"]: dup,
    [M + "🔩️beta/🟦️.ts"]: dup + "\n",
    [M + "🪛️gamma/🟦️.ts"]: "export const unique = 1;\n",
  },
  manifested: {
    [M + "🔣️.json"]: JSON.stringify({ "x-semio": { kind: "collection", members: [{ id: "demo/alpha", directory: "🔧️alpha", kind: "module", responsibility: "alpha" }, { id: "demo/beta", directory: "🔩️beta", kind: "module", responsibility: "beta", generator: "gen" }, { id: "demo/ghost", directory: "👻️ghost", kind: "module", responsibility: "ghost" }] } }),
    [M + "🔧️alpha/🟦️.ts"]: 'import { beta } from "demo-beta";\nimport type { T } from "demo-beta/types";\nexport { x } from "../🔩️beta/🟦️.ts";\nexport * from "./local";\nexport const alpha = (): string => beta();\nexport class Alpha {}\nexport default alpha;\n',
    [M + "🔧️alpha/local.ts"]: "export const local = 1;\n",
    [M + "🔩️beta/🟦️.ts"]: "export function beta(): string { return 'b'; }\nexport type T = string;\n",
    [M + "🔩️beta/🤖️generated/🟦️.ts"]: "export const g = 1;\n",
    [M + "🔩️beta/package.json"]: JSON.stringify({ name: "demo-beta", exports: { ".": "./🟦️.ts", "./types": "./🟦️.ts" } }),
    [M + "🔧️alpha/🐍️.py"]: "from demo.beta import thing\nimport os\n\ndef alpha():\n    return 1\n",
    [M + "🔩️beta/🐹️.go"]: "package beta\n\nimport \"fmt\"\n\nfunc Beta() { fmt.Println(1) }\n",
    [M + "🔧️alpha/🦀️.rs"]: "mod inner;\nuse super::sibling;\npub fn alpha() {}\n",
    [M + "🔧️alpha/inner.rs"]: "pub fn inner() {}\n",
    "🧰️framework/🛍️products/🧪️demo/🔨️modules/README.md": "# readme\n",
  },
  rustpaths: {
    [M + "🔧️alpha/🦀️.rs"]: '#[path = "sub/🦀️.rs"]\nmod sub;\nuse super::other;\npub fn alpha() {}\n',
    [M + "🔧️alpha/sub/🦀️.rs"]: "pub fn sub() {}\n",
  },
};
const out = process.argv[2];
const result = {};
for (const [name, files] of Object.entries(cases)) {
  const root = mkdtempSync(join(tmpdir(), "census-"));
  const all = { "📋️project.json": project, [taxonomyPath]: readFileSync(R + taxonomyPath, "utf8"), [policyPath]: readFileSync(R + policyPath, "utf8"), ...files };
  for (const [rel, text] of Object.entries(all)) { mkdirSync(dirname(join(root, rel)), { recursive: true }); writeFileSync(join(root, rel), text); }
  let census;
  try { census = buildSemanticCensus(root); } catch (e) { result[name] = { files, error: String(e.message) }; rmSync(root, { recursive: true, force: true }); continue; }
  result[name] = { files, census_json: renderSemanticCensusJson(census), census_md: renderSemanticCensusMarkdown(census), duplicates_json: renderSemanticDuplicatesJson(census), duplicates_md: renderSemanticDuplicatesMarkdown(census) };
  rmSync(root, { recursive: true, force: true });
}
mkdirSync(dirname(out), { recursive: true });
writeFileSync(out, JSON.stringify({ taxonomyPath, policyPath, project, cases: result }, null, 1));
for (const [k, v] of Object.entries(result)) console.error(k, v.error ?? (v.census_json.length + " bytes"));
