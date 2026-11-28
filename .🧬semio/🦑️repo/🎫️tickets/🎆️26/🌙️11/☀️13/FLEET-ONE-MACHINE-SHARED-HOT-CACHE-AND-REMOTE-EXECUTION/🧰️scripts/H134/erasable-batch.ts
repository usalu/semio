import { rewriteParameterProperties } from "./erasable-fix.ts";
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import ts from "typescript";
const [list, outDir] = process.argv.slice(2);
const files = [...new Set(readFileSync(list, "utf8").split("\n").filter((l) => l.endsWith("param-property")).map((l) => l.slice(0, l.lastIndexOf(":"))))];
let changed = 0; const issues: string[] = [];
for (const f of files) {
  const text = readFileSync(f, "utf8"), r = rewriteParameterProperties(f, text);
  issues.push(...r.issues);
  const re = ts.createSourceFile(f, r.out, ts.ScriptTarget.Latest, true, f.endsWith("x") ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  let left = 0; const walk = (n: ts.Node) => { if (ts.isParameterPropertyDeclaration(n, n.parent)) left++; ts.forEachChild(n, walk); }; walk(re);
  const diag = (re as any).parseDiagnostics?.length ?? 0;
  if (left || diag) issues.push(`${f} left=${left} parseDiagnostics=${diag}`);
  if (r.out !== text) { changed++; const to = join(outDir, f); mkdirSync(dirname(to), { recursive: true }); writeFileSync(to, r.out); }
}
console.log(JSON.stringify({ files: files.length, changed, issues }, null, 1));
