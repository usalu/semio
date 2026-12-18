import { join } from "node:path";
import { pathToFileURL } from "node:url";

const root = join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const modules = [
  ["🏗️build/🌐️remote-execution/🛰️sidecar/📮️spool/🟦️.ts"],
  ["🏗️build/🌡️host-capacity/📦️dependency-turn/🟦️.ts"],
  ["🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧩️segments/🟦️.ts"],
];
for (const [file] of modules) {
  const found = Object.keys(await import(pathToFileURL(join(root, file)).href));
  if (!found.length) throw Error(`The restored module has no exports: ${file}`);
  console.log(JSON.stringify({ file, exports: found }));
}
