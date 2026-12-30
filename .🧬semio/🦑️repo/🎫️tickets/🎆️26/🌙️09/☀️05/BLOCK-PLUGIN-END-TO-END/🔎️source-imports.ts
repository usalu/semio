import { readFileSync, realpathSync, statSync } from "node:fs";
import { dirname, extname, relative, resolve } from "node:path";
import ts from "typescript";

const workspace = process.cwd();
const pending = process.argv.slice(2).map(path => resolve(workspace, path));
const visited = new Set<string>();
const missing = new Map<string, Set<string>>();
const source = new Set([".ts", ".tsx", ".mts", ".mjs", ".js", ".jsx", ".json"]);
const show = (path: string) => relative(workspace, path).replaceAll("\\", "/");

while (pending.length) {
  const file = pending.pop()!;
  if (visited.has(file)) continue;
  visited.add(file);
  if (extname(file) === ".json") continue;
  let content: string;
  try { content = readFileSync(file, "utf8"); }
  catch { throw Error(`Cannot read initial or previously resolved source ${show(file)}`); }
  const { importedFiles } = ts.preProcessFile(content, true, true);
  const urls = Array.from(content.matchAll(/new URL\(\s*["'](\.{1,2}\/[^"']+)["']\s*,\s*import\.meta\.url\s*\)/gu), match => match[1]!);
  for (const specifier of [...importedFiles.map(item => item.fileName), ...urls]) {
    if (specifier.startsWith("@semio-tech/")) {
      try {
        const path = realpathSync(Bun.resolveSync(specifier, dirname(file)));
        if (/^(🧰️framework|✏️s|🌎️hub)\//u.test(show(path)) && source.has(extname(path))) pending.push(path);
      } catch {
        continue;
      }
      continue;
    }
    if (!(specifier.startsWith("./") || specifier.startsWith("../")) || !source.has(extname(specifier))) continue;
    const path = resolve(dirname(file), specifier);
    if (statSync(path, { throwIfNoEntry: false })?.isFile()) pending.push(path);
    else {
      const users = missing.get(path) ?? new Set<string>();
      users.add(file);
      missing.set(path, users);
    }
  }
}

console.log(`${visited.size} source paths examined`);
for (const [file, importers] of [...missing].sort(([left], [right]) => left.localeCompare(right))) {
  console.log(show(file), "<-", [...importers].map(show).join(", "));
}

if (process.env.SEMIO_IMPORT_HASHES) {
  const { createHash } = await import("node:crypto");
  const { writeFileSync } = await import("node:fs");
  writeFileSync(process.env.SEMIO_IMPORT_HASHES, [...visited].sort().map(file => `${createHash("sha256").update(readFileSync(file)).digest("hex")}  ${show(file)}`).join("\n") + "\n");
}
