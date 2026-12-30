import { createHash } from "node:crypto";
import { createReadStream, readFileSync, readdirSync, statSync, writeFileSync, openSync, readSync, closeSync } from "node:fs";
import { join, relative, resolve, dirname, posix } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import Ajv from "ajv";

const ticket = dirname(fileURLToPath(import.meta.url));
const site = "/Users/ueli/Documents/note.semio-tech.com";
const root = join(site, "🔌️plugin-modules"), generation = "/generations/" + "a".repeat(64) + "/🔌️plugin-modules/";
const manifest = JSON.parse(readFileSync(join(site, "site-release.json"), "utf8"));
const schema = JSON.parse(readFileSync(join(ticket, "generation-closure.schema.json"), "utf8"));
const validate = new Ajv().compile(schema);
const walk = dir => readdirSync(dir, { withFileTypes: true }).flatMap(item => item.isDirectory() ? walk(join(dir, item.name)) : item.isFile() ? [join(dir, item.name)] : (() => { throw Error("non-regular module entry"); })());
const all = walk(root).sort(), paths = new Set(all.map(path => relative(root, path)));
const sha = path => new Promise((ok, fail) => { const hash = createHash("sha256"), stream = createReadStream(path); stream.on("data", chunk => hash.update(chunk)); stream.on("end", () => ok(hash.digest("hex"))); stream.on("error", fail); });
const files = await Promise.all(all.map(async path => ({ path: relative(root, path), bytes: statSync(path).size, sha256: await sha(path) })));
const edges = [], unresolved = [], external = new Set();
function edge(from, spec, kind) {
  if (!spec.startsWith(".")) { external.add(spec); return; }
  const target = posix.normalize(posix.join(posix.dirname(from), spec.split(/[?#]/)[0]));
  if (target.startsWith("../") || !paths.has(target)) throw Error(`Missing or escaping ${kind}: ${from} -> ${spec}`);
  const relocated = new URL(spec, `https://fixture.invalid${generation}${from}`);
  if (decodeURI(relocated.pathname) !== generation + target) throw Error(`Move changes target: ${from} -> ${spec}`);
  edges.push({ from, to: target, kind });
}
for (const path of all.filter(path => path.endsWith(".js"))) {
  const from = relative(root, path), source = readFileSync(path, "utf8"), tree = ts.createSourceFile(from, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  if (tree.parseDiagnostics.length) throw Error(`Invalid JS syntax: ${from}`);
  const visit = node => {
    if ((ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) && node.moduleSpecifier && ts.isStringLiteral(node.moduleSpecifier)) edge(from, node.moduleSpecifier.text, "static-import");
    if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) {
      const arg = node.arguments[0];
      if (arg && ts.isStringLiteral(arg)) edge(from, arg.text, "dynamic-import");
      else unresolved.push({ from, kind: "dynamic-import", expression: node.getText(tree).slice(0, 180) });
    }
    if (ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === "getCoreModule" && node.arguments[0] && ts.isStringLiteral(node.arguments[0])) edge(from, "./" + node.arguments[0].text, "core-module");
    if (ts.isNewExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === "URL" && node.arguments?.length) {
      const arg = node.arguments[0];
      if (ts.isStringLiteral(arg) && arg.text.startsWith(".")) edge(from, arg.text, "url-literal");
      else if (!ts.isStringLiteral(arg)) unresolved.push({ from, kind: "dynamic-url", expression: node.getText(tree).slice(0, 180) });
    }
    ts.forEachChild(node, visit);
  }; visit(tree);
}
const bridge = "🗒️note/🌉️bridge.js", component = "🗒️note/semio_hub_note_component.js", host = "🗒️note/🟨️.js", receipt = "🗒️note/🧾️receipt.json", descriptor = "🗒️note/🛂️.descriptor.semio", transpile = "🗒️note/🧾️transpile.json";
const text = readFileSync(join(root, bridge), "utf8");
if (!text.includes('import(versionedUrl("./🟨️.js"))') || !text.includes('import(versionedUrl("./" + base + ".js"))') || !text.includes('return "semio_hub_note_component"') || !text.includes('"🧾️receipt.json"')) throw Error("Bridge shape changed: inspect dynamic references");
for (const [to,kind] of [[host,"bridge-host"],[component,"bridge-component"],[receipt,"bridge-receipt"],[descriptor,"publication-descriptor"],[transpile,"publication-metadata"]]) edge(bridge, "./" + posix.basename(to), kind);
if (edges.filter(row => row.from === component && row.kind === "core-module").length !== 3) throw Error("Unexpected core module count");
const receiptData = JSON.parse(readFileSync(join(root, receipt), "utf8"));
const transpileData = JSON.parse(readFileSync(join(root, transpile), "utf8"));
if (transpileData.rawComponentSha256 !== receiptData.wasmSha256 || transpileData.componentReceiptSha256 !== files.find(row => row.path === receipt)?.sha256) throw Error("Component metadata binding differs");
for (const row of edges.filter(row => row.from === component && row.kind === "core-module")) {
  const fd = openSync(join(root, row.to), "r"), header = Buffer.alloc(2);
  try { if (readSync(fd, header, 0, 2, 0) !== 2 || header[0] !== 0x1f || header[1] !== 0x8b) throw Error(`Core is not gzip: ${row.to}`); }
  finally { closeSync(fd); }
}
if (!edges.some(row => row.from === component && row.to.startsWith("🪞️vendor/"))) throw Error("Expected component-to-vendor imports missing");
const worker = "🧵️shard/🟨️shard-worker.js"; if (!paths.has(worker)) throw Error("Missing shared worker");
const html = readFileSync(join(site, "index.html"), "utf8"), entryReferences = [...html.matchAll(/(?:src|href)="([^"]+)"/g)].map(match => match[1]).filter(x => x.startsWith("/"));
for (const url of entryReferences) if (!statSync(join(site, decodeURI(url.split(/[?#]/)[0]))).isFile()) throw Error(`Missing entry reference: ${url}`);
const roots = [bridge, worker], visited = new Set(roots), pending = [...roots];
while (pending.length) { const from = pending.shift(); for (const row of edges) if (row.from === from && !visited.has(row.to)) { visited.add(row.to); pending.push(row.to); } }
const topLevelReferences = [];
for (const path of walk(join(site, "🧶️bundles")).filter(path => path.endsWith(".js"))) {
  const text = readFileSync(path, "utf8");
  for (const needle of ["🔌️plugin-modules", "🧵️shard", "🌉️bridge.js", "🛂️.descriptor.semio"]) if (text.includes(needle)) topLevelReferences.push({ file: relative(site, path), needle });
}
const result = { version: 1, artifact: manifest.artifact, files, edges, unresolved, external: [...external].sort(), entryReferences, roots, reachable: [...visited].sort(), topLevelReferences };
if (!validate(result)) throw Error(JSON.stringify(validate.errors));
writeFileSync(join(ticket, "🗑️generated/generation-closure.json"), JSON.stringify(result, null, 2) + "\n");
console.log(JSON.stringify({version:1,artifact:result.artifact,files:files.length,edges:edges.length,byKind:edges.reduce((a,x)=>(a[x.kind]=(a[x.kind]??0)+1,a),{}),unresolved,external:result.external,entryReferences,worker,reachable:result.reachable.length,topLevelReferences},null,2));
