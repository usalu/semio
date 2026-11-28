import ts from "typescript";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
const listed = spawnSync("git", ["ls-files", "-z", "--", "*.ts", "*.mts", "*.tsx"], { encoding: "utf8", maxBuffer: 1 << 30 }).stdout.split("\0").filter((p) => p && !p.startsWith(".\u{1F9EC}"));
const out: string[] = [];
for (const file of listed) {
  let text: string; try { text = readFileSync(file, "utf8"); } catch { continue; }
  const src = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, file.endsWith("x") ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  const visit = (n: ts.Node) => {
    let kind = "";
    if (ts.isParameterPropertyDeclaration(n, n.parent)) kind = "param-property";
    else if (ts.isEnumDeclaration(n)) kind = "enum";
    else if (ts.isModuleDeclaration(n) && !(ts.getCombinedModifierFlags(n) & ts.ModifierFlags.Ambient) && n.body && ts.isModuleBlock(n.body) && n.body.statements.some((s) => !ts.isInterfaceDeclaration(s) && !ts.isTypeAliasDeclaration(s))) kind = "namespace";
    else if (ts.isImportEqualsDeclaration(n) && ts.isExternalModuleReference(n.moduleReference)) kind = "import-require";
    else if (ts.isExportAssignment(n) && n.isExportEquals) kind = "export-equals";
    else if (ts.isTypeAssertionExpression(n)) kind = "angle-assertion";
    if (kind) out.push(`${file}:${src.getLineAndCharacterOfPosition(n.getStart()).line + 1} ${kind}`);
    ts.forEachChild(n, visit);
  };
  visit(src);
}
console.log(out.join("\n"));
