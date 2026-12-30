/** 🔗️ Checks live Energy and shared release sources for missing relative imports before graph capture. */
import {dirname, resolve} from "node:path";
import {relativeSpecifiersOfSourceV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧱️module-cut/🟦️.ts";

const roots = [
  "🧰️framework/🛍️products/💻️os",
  "🧰️framework/🔨️modules/🖱️ui",
  "🏢️semio-tech/🎡️play",
  "✏️s/🧑‍💻dev/🎭️variants/🔋️energy",
  "✏️s/🧑‍💻dev/🧩️catalog",
];
const glob = new Bun.Glob("**/*.{mjs,js,ts,tsx,mts}");
let scanned = 0;
const missing: {source: string; specifier: string}[] = [];
const pendingGenerated: typeof missing = [];
const flowBinding = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/🕸️bindings/flow_core.js");
for (const root of roots) {
  for await (const name of glob.scan({cwd: root, onlyFiles: true})) {
    if (name.split(/[\\/]/u).some(part => part === "node_modules" || part === "dist")) continue;
    const source = `${root}/${name}`;
    const specifiers = relativeSpecifiersOfSourceV1(await Bun.file(source).text());
    scanned++;
    for (const specifier of specifiers) {
      try { Bun.resolveSync(specifier, resolve(dirname(source))); }
      catch {
        const flowOutput = resolve(dirname(source), specifier) === flowBinding;
        (flowOutput ? pendingGenerated : missing).push({source, specifier});
      }
    }
  }
}
console.log(JSON.stringify({scanned, missing, pendingGenerated}, null, 2));
if (missing.length) process.exitCode = 1;
