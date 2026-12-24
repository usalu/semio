/** 🔗️ Rebinds the node_modules links of a frozen copy so that workspace packages resolve inside the copy. usage: repo tools exec --light bun -- frozen-link.ts <absolute-copy-root> */
import { existsSync, lstatSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";

const live = resolve(import.meta.dir, "../../../../../../..");
const copy = resolve(process.argv[2] ?? "");
if (copy === live || !existsSync(join(copy, ".frozen-ready"))) throw new Error("usage: frozen-link.ts <ready frozen copy, never the live tree>");
const { landBindDependenciesV1 } = await import(join(live, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts"));
const folders: string[] = [];
const walk = (folder: string, depth: number): void => {
  for (const entry of readdirSync(join(copy, folder), { withFileTypes: true })) {
    if (entry.name === "node_modules") {
      if (entry.isSymbolicLink()) folders.push(folder);
    } else if (entry.isDirectory() && depth > 0 && !entry.name.startsWith(".") && entry.name !== "target") walk(join(folder, entry.name), depth - 1);
  }
};
walk("", 8);
for (const [index, folder] of folders.entries()) {
  console.log(`${index + 1}/${folders.length} ${folder || "."}`);
  landBindDependenciesV1(live, copy, undefined, folder);
}
console.log(`bound ${folders.length} node_modules folders; root is ${lstatSync(join(copy, "node_modules")).isSymbolicLink() ? "still a link" : "a real folder"}`);
