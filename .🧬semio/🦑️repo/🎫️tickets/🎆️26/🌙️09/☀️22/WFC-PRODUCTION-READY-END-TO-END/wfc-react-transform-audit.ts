/** 🔎️ Parses authored WFC React entry reachability without producing a bundle. */
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import ts from "typescript";
import { transform } from "esbuild";
import engines from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📇️catalog.json" with { type: "json" };
const root = process.cwd(), rendererRoot = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
const entry = resolve(root, "✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🚀️entry/🟦️.ts");
const selected = resolve(rendererRoot, "🖥️renderer/⚛️react.ts");
const excluded = /^(node:|virtual:|\/@|data:|https?:)|[?&](raw|url|worker)|\.(wasm|css|svg|woff2)$/u;
const products = [...engines.packages.map(row => row.packageName), "@semio-tech/flow-core"];
const queue = [entry], seen = new Set<string>(), failures: { file: string; error: string }[] = [], missing: { file: string; source: string }[] = [];
const short = (file: string) => relative(root,file).replaceAll("\\", "/");
function locate(source: string, importer: string): string | undefined {
  if (source === "virtual:semio-active-renderer") return selected;
  if (excluded.test(source) || source.includes("🤖️generated/") || products.some(name => source === name || source.startsWith(name + "/"))) return;
  if (source.startsWith(".") || source.startsWith("/")) {
    const found = ["", ".ts", ".tsx", ".js", "/index.ts"].map(ext => resolve(dirname(importer),source) + ext).find(path => existsSync(path) && statSync(path).isFile());
    if (!found) missing.push({ file: short(importer), source });
    return found;
  }
  if (!source.startsWith("@semio-tech/")) return;
  try { return Bun.resolveSync(source, dirname(importer)); } catch { missing.push({ file: short(importer), source }); return; }
}
function imports(text: string, file: string, workerOnly = false): string[] {
  const parsed = ts.createSourceFile(file,text,ts.ScriptTarget.Latest,true,file.endsWith(".tsx") ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  const found = new Set<string>();
  const add = (node: ts.Node | undefined) => { if (node && ts.isStringLiteralLike(node)) found.add(node.text); };
  function visit(node: ts.Node) {
    if (!workerOnly && ts.isImportDeclaration(node) && !node.importClause?.isTypeOnly) add(node.moduleSpecifier);
    if (!workerOnly && ts.isExportDeclaration(node) && !node.isTypeOnly) add(node.moduleSpecifier);
    if (!workerOnly && ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) add(node.arguments[0]);
    if (ts.isNewExpression(node) && ts.isIdentifier(node.expression) && (node.expression.text === "Worker" || node.expression.text === "SharedWorker")) {
      const url = node.arguments?.[0]; if (url && ts.isNewExpression(url) && ts.isIdentifier(url.expression) && url.expression.text === "URL") add(url.arguments?.[0]);
    }
    ts.forEachChild(node,visit);
  }
  visit(parsed); return [...found];
}
let parsedCount = 0;
while (queue.length) {
  const batch = queue.splice(0,8);
  await Promise.all(batch.map(async file => {
    if (seen.has(file)) return; seen.add(file);
    if (!existsSync(file) || !statSync(file).isFile()) { missing.push({ file: short(file), source: "entry" }); return; }
    if (!/\.(?:tsx?|[cm]?js)$/u.test(file)) return;
    const text = readFileSync(file,"utf8"), loader = file.endsWith(".tsx") ? "tsx" : file.endsWith(".ts") ? "ts" : "js";
    parsedCount++;
    let code = text;
    try { code = (await transform(text,{loader,jsx:"automatic",format:"esm",target:"esnext",tsconfigRaw:"{}",sourcefile:short(file)})).code; }
    catch (error) { failures.push({file:short(file),error:String(error).slice(0,2000)}); }
    for (const source of [...imports(code,file), ...imports(text,file,true)]) { const path = locate(source,file); if (path && !seen.has(path)) queue.push(path); }
  }));
}
console.log(JSON.stringify({entry:short(entry),renderer:short(selected),visited:seen.size,parsed:parsedCount,missing,failures},null,2));
if (missing.length || failures.length) process.exitCode = 1;
