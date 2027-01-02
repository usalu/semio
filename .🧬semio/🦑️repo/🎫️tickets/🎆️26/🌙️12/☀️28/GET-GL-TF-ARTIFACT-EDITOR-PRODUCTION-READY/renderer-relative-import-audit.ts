import { readdir, stat } from "node:fs/promises";
import { dirname, extname, relative, resolve } from "node:path";

const root = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine");
const sources = [".ts", ".tsx", ".mts", ".js", ".jsx", ".mjs"];
const extensions = [...sources, ".json", ".css"];
const scanners = new Map([
  [".ts", new Bun.Transpiler({ loader: "ts" })],
  [".tsx", new Bun.Transpiler({ loader: "tsx" })],
  [".mts", new Bun.Transpiler({ loader: "ts" })],
  [".js", new Bun.Transpiler({ loader: "js" })],
  [".jsx", new Bun.Transpiler({ loader: "jsx" })],
  [".mjs", new Bun.Transpiler({ loader: "js" })],
]);
const ignored = new Set(["🧪️tests", "📖️stories", "🧫️fixtures", "node_modules", ".git", ".cache"]);

async function* liveFiles(folder: string): AsyncGenerator<string> {
  for (const entry of await readdir(folder, { withFileTypes: true })) {
    const path = resolve(folder, entry.name);
    if (entry.isDirectory() && !ignored.has(entry.name)) yield* liveFiles(path);
    else if (entry.isFile() && scanners.has(extname(path)) && !/\.(?:test|stories|d)\.[cm]?[tj]sx?$/u.test(entry.name)) yield path;
  }
}

async function resolves(importer: string, specifier: string) {
  const path = resolve(dirname(importer), specifier.replace(/[?#].*$/u, ""));
  const candidates = extname(path)
    ? [path, ...(path.endsWith(".js") ? [path.slice(0, -3) + ".ts", path.slice(0, -3) + ".tsx"] : [])]
    : [path, ...extensions.flatMap(extension => [path + extension, resolve(path, "index" + extension)])];
  for (const candidate of candidates) {
    if ((await stat(candidate).catch(() => undefined))?.isFile()) return true;
  }
  return false;
}

const missing = [];
let sourcesScanned = 0, importsScanned = 0;
for await (const source of liveFiles(root)) {
  const scanner = scanners.get(extname(source))!;
  const content = (await Bun.file(source).text()).replace(/^#![^\r\n]*/u, "");
  for (const { path } of scanner.scanImports(content)) {
    if (!/^\.\.?\//u.test(path)) continue;
    importsScanned++;
    if (!await resolves(source, path)) missing.push({ source: relative(root, source), target: path });
  }
  sourcesScanned++;
}
console.log(JSON.stringify({ sourcesScanned, importsScanned, missing }, null, 2));
process.exitCode = missing.length ? 1 : 0;
