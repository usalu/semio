/** 🔌️ Requires every method the interface declares on an engine session to exist in the built package.
 * <bun> <this file> <tree> [wasm-packages folder]. A syntax pass over declarations; optional members are not required. */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const tree = resolve(process.argv[2]!), packages = resolve(process.argv[3] ?? join(tree, ".cache/b/p/m/browser/release/wasm-packages"));
const ts = createRequire(join(tree, "package.json"))("typescript") as typeof import("typescript");
const elements = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const declarations = [`${elements}/🪪️WasmSessionLoader/🟦️.tsx`, "🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx", `${elements}/🕸️NodeGraph/📋️runtime/🟦️.ts`];

type Declared = { members: { name: string; optional: boolean }[]; bases: string[] };
const source = (path: string) => ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
const declared = new Map<string, Declared>();
const members = (nodes: readonly import("typescript").TypeElement[]) => nodes.flatMap((node) => {
  const callable = ts.isMethodSignature(node) || (ts.isPropertySignature(node) && node.type !== undefined && ts.isFunctionTypeNode(node.type));
  return callable && node.name ? [{ name: node.name.getText().replace(/["']/gu, ""), optional: node.questionToken !== undefined }] : [];
});
const shape = (type: import("typescript").TypeNode): Declared => {
  if (ts.isTypeLiteralNode(type)) return { members: members(type.members), bases: [] };
  if (ts.isTypeReferenceNode(type)) return type.typeName.getText() === "Readonly" && type.typeArguments ? shape(type.typeArguments[0]!) : { members: [], bases: [type.typeName.getText()] };
  if (ts.isIntersectionTypeNode(type)) return type.types.map(shape).reduce((all, part) => ({ members: [...all.members, ...part.members], bases: [...all.bases, ...part.bases] }), { members: [], bases: [] });
  return { members: [], bases: [] };
};
for (const path of declarations) {
  const file = source(join(tree, path));
  file.forEachChild((node) => {
    if (ts.isTypeAliasDeclaration(node)) declared.set(node.name.text, shape(node.type));
    else if (ts.isInterfaceDeclaration(node)) declared.set(node.name.text, { members: members(node.members), bases: (node.heritageClauses ?? []).flatMap((clause) => clause.types.map((base) => base.expression.getText())) });
  });
}
const required = (name: string, seen = new Set<string>()): string[] => {
  const row = declared.get(name);
  if (!row || seen.has(name)) return [];
  seen.add(name);
  return [...row.members.filter((member) => !member.optional).map((member) => member.name), ...row.bases.flatMap((base) => required(base, seen))];
};

const built = new Map<string, Set<string>>();
for (const folder of existsSync(packages) ? readdirSync(packages) : []) for (const name of readdirSync(join(packages, folder))) {
  if (!name.endsWith(".d.ts") || name.endsWith("_bg.wasm.d.ts")) continue;
  source(join(packages, folder, name)).forEachChild((node) => {
    if (ts.isClassDeclaration(node) && node.name) built.set(node.name.text, new Set(node.members.flatMap((member) => (member.name ? [member.name.getText()] : []))));
  });
}

let failures = 0;
for (const [type, classes] of [["RasterWasmSession", ["RasterSession"]], ["MapWasmSession", ["MapSession"]], ["TerrainWasmSession", ["TerrainSession"]], ["EditorWasmSession", ["EditorSession"]], ["NodeGraphSessionV1", ["GraphSession", "DagSession"]]] as const) {
  const wanted = [...new Set(required(type))], offered = new Set(classes.flatMap((name) => [...(built.get(name) ?? [])]));
  const missing = wanted.filter((name) => !offered.has(name));
  console.log(`${type}: ${wanted.length} methods declared, ${missing.length} missing in ${classes.join("/")}${missing.length ? `: ${missing.join(", ")}` : ""}`);
  if (!wanted.length || missing.length) failures++;
}
process.exit(failures ? 1 : 0);
