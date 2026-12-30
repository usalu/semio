/** 🔁️ The worker import graph of the live tree with the patched files laid over it has no cycle. */
import { expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
const ts = (await import("/Users/ueli/Documents/semio/node_modules/typescript/lib/typescript.js")).default;
const live = "/Users/ueli/Documents/semio", patched = `${process.env.TREE}`, relative = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker";
const walk = (dir: string): string[] => !existsSync(dir) ? [] : readdirSync(dir).flatMap(name => name === "node_modules" ? [] : statSync(join(dir, name)).isDirectory() ? walk(join(dir, name)) : /\.tsx?$/u.test(name) ? [join(dir, name)] : []);
const files = new Set([...walk(join(live, relative)).map(file => file.slice(live.length + 1)), ...walk(join(patched, relative)).map(file => file.slice(patched.length + 1))].filter(file => !file.includes("🧪️tests")));
const read = (file: string) => readFileSync(existsSync(join(patched, file)) ? join(patched, file) : join(live, file), "utf8");
test("no cycle", () => {
  const graph = new Map([...files].map(file => [file, ts.preProcessFile(read(file), true, true).importedFiles.map((entry: any) => entry.fileName).filter((name: string) => name.startsWith(".")).map((name: string) => resolve("/", dirname(file), name).slice(1)).filter((target: string) => files.has(target)) as string[]]));
  const cycles: string[][] = [], index = new Map<string, number>(), low = new Map<string, number>(), stack: string[] = [], on = new Set<string>();
  const visit = (node: string) => {
    index.set(node, index.size); low.set(node, index.get(node)!); stack.push(node); on.add(node);
    for (const next of graph.get(node)!) if (!index.has(next)) { visit(next); low.set(node, Math.min(low.get(node)!, low.get(next)!)); } else if (on.has(next)) low.set(node, Math.min(low.get(node)!, index.get(next)!));
    if (low.get(node) !== index.get(node)) return;
    const part: string[] = []; let member: string;
    do { member = stack.pop()!; on.delete(member); part.push(member.slice(relative.length)); } while (member !== node);
    if (part.length > 1) cycles.push(part);
  };
  for (const file of files) if (!index.has(file)) visit(file);
  expect(cycles).toEqual([]);
});
