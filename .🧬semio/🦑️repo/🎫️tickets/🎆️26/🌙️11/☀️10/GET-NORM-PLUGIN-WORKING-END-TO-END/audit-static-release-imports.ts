import { statSync } from "node:fs";
import { dirname, extname, resolve } from "node:path";
import ts from "typescript";

const roots = process.argv.slice(2);
if (!roots.length) throw Error("At least one source root is required");

const files = Bun.spawnSync([
  "rg", "--files", "-uu", "-g", "*.ts", "-g", "*.tsx", "-g", "*.mts",
  "-g", "*.js", "-g", "*.mjs", "-g", "!**/node_modules/**", "-g", "!**/target/**",
  "-g", "!**/.cache/**", "-g", "!**/.git/**", "-g", "!**/⚡️cache/**",
  "-g", "!**/🧪️tests/**", "-g", "!**/🧫️fixtures/**", "-g", "!**/🗑️generated/**",
  ...roots,
], { stderr: "pipe" });
if (files.exitCode !== 0) throw Error(files.stderr.toString());

const extensions = new Map([
  [".js", [".ts", ".tsx"]], [".mjs", [".mts"]], [".cjs", [".cts"]],
  ["", [".ts", ".tsx", ".mts", ".js", ".mjs", ".json", "/index.ts", "/index.js"]],
]);
const isFile = (name: string) => !!statSync(name, { throwIfNoEntry: false })?.isFile();
const sourceFiles = files.stdout.toString().trim().split("\n").filter(name =>
  name && !/\.(?:d\.[cm]?ts|test\.[cm]?[jt]sx?|spec\.[cm]?[jt]sx?)$/u.test(name)
);

let imports = 0;
const missing = [];
for (const file of sourceFiles) {
  const text = await Bun.file(file).text();
  const source = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, false);
  for (const statement of source.statements) {
    if (!ts.isImportDeclaration(statement) && !ts.isExportDeclaration(statement)) continue;
    if (ts.isImportDeclaration(statement) && statement.importClause?.isTypeOnly) continue;
    if (ts.isExportDeclaration(statement) && statement.isTypeOnly) continue;
    const specifier = statement.moduleSpecifier;
    if (!specifier || !ts.isStringLiteralLike(specifier) || !/^\.\.?\//u.test(specifier.text)) continue;
    if (/[?#]/u.test(specifier.text)) continue;
    imports++;
    const path = resolve(dirname(file), specifier.text);
    const extension = extname(path);
    const base = extension ? path.slice(0, -extension.length) : path;
    if (isFile(path) || extensions.get(extension)?.some(candidate => isFile(base + candidate))) continue;
    const line = source.getLineAndCharacterOfPosition(specifier.getStart(source)).line + 1;
    missing.push({ file, line, specifier: specifier.text });
  }
}
console.log(JSON.stringify({ files: sourceFiles.length, imports, missing }, null, 2));
