import ts from "/Users/ueli/Documents/semio/node_modules/typescript/lib/typescript.js";
import fs from "node:fs";
import path from "node:path";
const skip = new Set([".cache", "node_modules", "🗑️generated", ".git", "target", "🎯️target"]);
const out = [];
const walk = d => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { if (skip.has(e.name)) continue; const p = path.join(d, e.name); if (e.isDirectory()) walk(p); else if (/\.(ts|tsx|mts|cts)$/.test(e.name) && !/\.d\.[mc]?ts$/.test(e.name)) scan(p); } };
const scan = f => {
  const sf = ts.createSourceFile(f, fs.readFileSync(f, "utf8"), ts.ScriptTarget.ESNext, true, f.endsWith("x") ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  const ambient = n => !!(ts.getCombinedModifierFlags(n) & ts.ModifierFlags.Ambient);
  const v = n => {
    const at = (k) => out.push(`${f}:${sf.getLineAndCharacterOfPosition(n.getStart()).line + 1}:${k}`);
    if (ts.isParameter(n) && ts.isConstructorDeclaration(n.parent) && n.modifiers?.some(m => [ts.SyntaxKind.PublicKeyword, ts.SyntaxKind.PrivateKeyword, ts.SyntaxKind.ProtectedKeyword, ts.SyntaxKind.ReadonlyKeyword].includes(m.kind))) at("param-prop");
    else if (ts.isEnumDeclaration(n) && !ambient(n)) at("enum");
    else if (ts.isModuleDeclaration(n) && !ambient(n) && !(n.flags & ts.NodeFlags.GlobalAugmentation) && ts.getModuleInstanceState?.(n) !== 0 && !ts.isStringLiteral(n.name)) at("namespace");
    else if (ts.isImportEqualsDeclaration(n) && ts.isExternalModuleReference(n.moduleReference)) at("import-require");
    else if (ts.isExportAssignment(n) && n.isExportEquals) at("export-equals");
    ts.forEachChild(n, v);
  };
  v(sf);
};
for (const r of process.argv.slice(2)) walk(r);
console.log(out.join("\n"));
console.error(out.length);
