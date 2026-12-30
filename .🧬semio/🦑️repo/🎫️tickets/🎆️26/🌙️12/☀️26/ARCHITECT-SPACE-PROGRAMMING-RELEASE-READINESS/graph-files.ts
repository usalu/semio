import { existsSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
const workspace = resolve(import.meta.dir, "../../../../../../..");
const [output, ...entries] = process.argv.slice(2);
const seen = new Set<string>(), queue = entries.map((entry) => resolve(workspace, entry));
const loaders: Record<string, "ts" | "tsx" | "js" | "jsx"> = { ts: "ts", tsx: "tsx", js: "js", jsx: "jsx", mjs: "js" };
while (queue.length) {
  const file = queue.pop()!;
  if (seen.has(file) || file.includes("/node_modules/")) continue;
  seen.add(file);
  const loader = loaders[file.split(".").pop()!];
  if (!loader || !existsSync(file)) continue;
  const text = readFileSync(file, "utf8");
  const sources = new Set([...text.matchAll(/(?:from|import)\s*\(?\s*["']([^"']+)["']/gu)].map((match) => match[1]!.split("?")[0]!));
  for (const match of text.matchAll(/new URL\(\s*["'](\.{1,2}\/[^"']+)["']/gu)) sources.add(match[1]!);
  for (const source of sources) {
    if (source.startsWith(".")) {
      const base = resolve(dirname(file), source);
      queue.push(["", ".ts", ".tsx", ".js", "/index.ts"].map((suffix) => base + suffix).find((path) => existsSync(path) && statSync(path).isFile()) ?? base);
    } else if (source.startsWith("@semio-tech/")) try { queue.push(Bun.resolveSync(source, dirname(file))); } catch {}
  }
}
const files = [...seen].map((file) => relative(workspace, file)).filter((file) => !file.startsWith("..") && !file.startsWith(".cache")).sort();
writeFileSync(output!, files.join("\n") + "\n");
console.log(files.length, "files");
