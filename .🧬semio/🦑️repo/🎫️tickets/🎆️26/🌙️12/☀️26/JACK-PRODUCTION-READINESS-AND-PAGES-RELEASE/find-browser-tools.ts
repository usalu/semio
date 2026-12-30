import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
const roots = ["🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow", "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev"];
async function scan(dir: string) {
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    if (entry.name.startsWith(".") || ["node_modules", "target", "dist", "🗑️generated"].includes(entry.name)) continue;
    const path = join(dir, entry.name);
    if (entry.isDirectory()) await scan(path);
    else if (entry.isFile() && /\.(?:ts|json|yaml|yml|mjs)$/u.test(entry.name)) {
      const text = await readFile(path, "utf8");
      text.split("\n").forEach((line,i)=>{if(/bundleFlowBrowserModule|browser-package.*build|flow-browser/u.test(line)&&line.length<800)console.log(`${path}:${i+1}:${line.trim()}`)});
    }
  }
}
for (const root of roots) await scan(root);
