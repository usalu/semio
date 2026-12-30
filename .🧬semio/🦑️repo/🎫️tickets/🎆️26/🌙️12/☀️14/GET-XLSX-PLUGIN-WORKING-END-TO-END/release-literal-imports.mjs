import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import ts from "typescript";

process.chdir(process.argv[2] ?? ".");

const authoredRoots = [
  "🧰️framework",
  "✏️s",
  "🌎️hub",
  "🏢️semio-tech",
  "🎓️teaching",
  "♻️mit-bestand",
].filter(existsSync);
const roots = process.argv.length > 3 ? process.argv.slice(3) : authoredRoots;
const ignored = new Set(["node_modules", ".git", ".cache", "🗑️generated"]);
const glob = new Bun.Glob("**/*.{ts,tsx,mts,cts,js,jsx,mjs,cjs}");
const search = Bun.which("rg");
const inventory = search && Bun.spawnSync([
  search, "--files", "--no-ignore",
  ...[...ignored].flatMap(directory => ["-g", `!**/${directory}/**`]),
  ...["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"].flatMap(extension => ["-g", `*.${extension}`]),
  ...roots,
], { maxBuffer: 40000000 });
const files = inventory && inventory.exitCode === 0
  ? inventory.stdout.toString().trim().split("\n")
  : roots.flatMap(root => Array.from(glob.scanSync(root), file => join(root, file)))
    .filter(file => !file.split(/[/\\]/u).some(part => ignored.has(part)));

const missing = [], scannerErrors = [];
let literalImports = 0;
const resolutions = new Map();
function resolves(file, specifier) {
  const target = join(dirname(file), specifier.split("?")[0]);
  const result = resolutions.get(target);
  if (result !== undefined) return result;
  const options = [target, ...["ts", "tsx", "js", "jsx", "mjs", "mts", "cjs", "cts"].flatMap(extension =>
    [`${target}.${extension}`, join(target, `index.${extension}`)])];
  if (/\.jsx?$/u.test(target)) options.push(target.replace(/\.jsx?$/u, ".ts"), target.replace(/\.jsx?$/u, ".tsx"));
  if (/\.[cm]js$/u.test(target)) options.push(target.replace(/js$/u, "ts"));
  const found = options.some(existsSync);
  resolutions.set(target, found);
  return found;
}

for (const file of files) {
  try {
    const source = readFileSync(file, "utf8");
    const syntax = ts.createSourceFile(file, source, ts.ScriptTarget.Latest);
    const paths = new Map();
    const collect = (literal, kind) => {
      if (literal && ts.isStringLiteralLike(literal) && /^\.{1,2}\//u.test(literal.text)) {
        paths.set(literal.text, kind);
      }
    };
    const visit = node => {
      if (ts.isImportDeclaration(node)) collect(node.moduleSpecifier, node.importClause?.isTypeOnly ? "type declaration" : "import declaration");
      if (ts.isExportDeclaration(node)) collect(node.moduleSpecifier, "export declaration");
      if (ts.isImportEqualsDeclaration(node) && ts.isExternalModuleReference(node.moduleReference)) collect(node.moduleReference.expression, "import equals");
      if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) collect(node.arguments[0], "dynamic import");
      if (ts.isImportTypeNode(node) && ts.isLiteralTypeNode(node.argument)) collect(node.argument.literal, "type import");
      ts.forEachChild(node, visit);
    };
    visit(syntax);
    literalImports += paths.size;
    for (const [specifier, kind] of paths) {
      if (!resolves(file, specifier)) missing.push([file, kind, specifier]);
    }
  } catch (error) {
    scannerErrors.push([file, String(error).slice(0, 250)]);
  }
}
console.log(JSON.stringify({ files: files.length, literalImports, missing, scannerErrors }));
