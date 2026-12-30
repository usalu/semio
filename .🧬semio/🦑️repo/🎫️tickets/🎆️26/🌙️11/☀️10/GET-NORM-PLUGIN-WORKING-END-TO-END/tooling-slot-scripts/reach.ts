/** 🧭️ Read-only: which of the named files the import closure (static, re-export and literal dynamic imports) of an entry script reaches, with one chain each. usage: bun reach.ts <entry> <path fragment>... */
const ts = require(require.resolve("typescript", { paths: [process.cwd() + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"] }));
import { readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
const isFile = (path: string) => { try { return statSync(path).isFile(); } catch { return false; } };
const [entry, ...wanted] = process.argv.slice(2), from = new Map<string, string | undefined>([[resolve(entry!), undefined]]), queue = [resolve(entry!)];
for (let index = 0; index < queue.length; index++) {
  const file = queue[index]!;
  if (!/\.[mc]?[jt]sx?$/.test(file)) continue;
  for (const { fileName } of ts.preProcessFile(readFileSync(file, "utf8"), true, true).importedFiles) {
    if (!fileName.startsWith(".")) continue;
    const base = resolve(dirname(file), fileName), next = [base, base + ".ts", base + ".tsx", join(base, "index.ts")].find(isFile);
    if (next && !from.has(next)) { from.set(next, file); queue.push(next); }
  }
}
console.log("modules", queue.length);
for (const fragment of wanted) {
  const hit = queue.find(file => file.includes(fragment));
  const chain: string[] = [];
  for (let at = hit; at; at = from.get(at)) chain.unshift(at.slice(process.cwd().length + 1).replace(/🧰️framework\/🛍️products\/🦑️repo\/🔨️modules\/📚️library/, "<lib>"));
  console.log(fragment, hit ? "REACHED\n  " + chain.join("\n  -> ") : "not reached");
}
