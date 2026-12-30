import { readFileSync } from "node:fs";
import { dirname } from "node:path";
import ts from "typescript";

/** 🕸️ Static value-import closure of a browser entry: prints every edge into a matching external package with one import chain.
 * Usage from the workspace root: `bun <this file> [pattern] [entry]`. */
const root = process.cwd();
const wanted = new RegExp(process.argv[2] ?? "^(three($|/|-)|@react-three/|troika|@monogrid|@xyflow/)", "u");
const entry = process.argv[3] ?? `${root}/✏️s/🧑‍💻dev/🎭️variants/📘️stdio-pdf/🚀️entry/🟦️.ts`;
const parents = new Map<string, string | null>([[entry, null]]), queue = [entry], hits = new Map<string, Set<string>>(), unresolved = new Set<string>();
const valueSpecifiers = (file: string): string[] => {
  const source = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, false, file.endsWith("x") ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  const out: string[] = [];
  const typed = (bindings: readonly { isTypeOnly: boolean }[]) => bindings.length > 0 && bindings.every(binding => binding.isTypeOnly);
  for (const node of source.statements) {
    if (ts.isImportDeclaration(node)) {
      const clause = node.importClause;
      if (clause?.isTypeOnly || (clause && !clause.name && clause.namedBindings && ts.isNamedImports(clause.namedBindings) && typed(clause.namedBindings.elements))) continue;
      out.push((node.moduleSpecifier as ts.StringLiteral).text);
    } else if (ts.isExportDeclaration(node) && node.moduleSpecifier && !node.isTypeOnly) {
      if (node.exportClause && ts.isNamedExports(node.exportClause) && typed(node.exportClause.elements)) continue;
      out.push((node.moduleSpecifier as ts.StringLiteral).text);
    }
  }
  return out;
};
for (let at = 0; at < queue.length; at++) {
  const file = queue[at]!;
  if (!/\.(?:tsx?|mts|mjs|js)$/u.test(file)) continue;
  for (const specifier of valueSpecifiers(file)) {
    if (wanted.test(specifier)) { (hits.get(file) ?? hits.set(file, new Set()).get(file)!).add(specifier); continue; }
    if (specifier.startsWith("virtual:") || specifier.startsWith("node:")) continue;
    let target: string;
    try { target = Bun.resolveSync(specifier.split("?")[0]!, dirname(file)); } catch { unresolved.add(specifier); continue; }
    if (process.env.GRAPH_DEBUG && !target.startsWith(root)) console.log("outside", specifier, target);
    const guarded = process.env.TARGET ? new RegExp(process.env.TARGET, "u") : null;
    if (guarded?.test(target) && !guarded.test(file)) console.log(`EDGE ${file.replace(`${root}/`, "")} -> ${target.replace(`${root}/`, "")}`);
    if (target.includes("/node_modules/") && !specifier.startsWith("@semio-tech/") || parents.has(target)) continue;
    if (!specifier.startsWith(".") && !specifier.startsWith("/") && !specifier.startsWith("@semio-tech/")) continue;
    parents.set(target, file);
    queue.push(target);
  }
}
const short = (file: string) => file.replace(`${root}/`, "");
console.log(`modules ${parents.size}; unresolved ${[...unresolved].join(", ")}`);
for (const [file, specifiers] of hits) {
  const chain: string[] = [];
  for (let id: string | null = file; id; id = parents.get(id) ?? null) chain.push(short(id));
  console.log(`HIT ${short(file)}: ${[...specifiers].join(" ")}\n    via ${chain.slice(1, process.env.FULL ? 99 : 4).join(" <- ")}`);
}
