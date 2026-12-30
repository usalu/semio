import { existsSync } from "node:fs";
import { dirname, extname, isAbsolute, relative, resolve, sep } from "node:path";

const [frozenRoot, ...pins] = process.argv.slice(2);
if (!frozenRoot || pins.length === 0) throw new Error("Provide the frozen source root and workspace-relative source pins");

const workspace = resolve(process.env.SEMIO_SITE_SOURCE_ROOT ?? process.cwd());
const paths = new Set(pins.map(path => resolve(workspace, path)));
const loaders = { ".tsx": new Bun.Transpiler({ loader: "tsx" }), ".ts": new Bun.Transpiler({ loader: "ts" }) };
const extensions = [".ts", ".tsx", ".mts", ".js", ".mjs", ".jsx", ".json"];
const missing: string[] = [];

function existsInRelease(path: string) {
  const name = relative(workspace, path);
  if (name === ".." || name.startsWith(".." + sep) || isAbsolute(name)) return false;
  return paths.has(path) || existsSync(resolve(frozenRoot!, name));
}

for (const path of paths) {
  const extension = extname(path);
  const parser = extension === ".ts" || extension === ".tsx" ? loaders[extension] : undefined;
  if (!parser) continue;
  const source = await Bun.file(path).text();
  for (const found of parser.scanImports(source)) {
    const target = found.path.split("?")[0]!;
    if (!target.startsWith("./") && !target.startsWith("../")) continue;
    const requested = resolve(dirname(path), target);
    const candidates = [requested, ...extensions.flatMap(suffix => [requested + suffix, resolve(requested, "index" + suffix)])];
    const requestedExtension = extname(requested);
    if (requestedExtension === ".js" || requestedExtension === ".mjs") {
      const base = requested.slice(0, -requestedExtension.length);
      candidates.push(base + ".ts", base + ".mts", base + ".tsx");
    }
    if (!candidates.some(existsInRelease)) missing.push(relative(workspace, path) + " imports " + found.path);
  }
}

if (missing.length > 0) throw new Error("Missing runtime imports in the staged source:\n" + missing.join("\n"));
console.log("Verified relative runtime imports from " + paths.size + " pinned sources.");
