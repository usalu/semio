import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { emitTypeScriptDeclarations } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🟦️typescript/🧬️declarations/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const dimension = process.argv[2];
if (dimension !== "2" && dimension !== "3") throw Error("Specify FEM dimension 2 or 3");
const artifact = dimension === "2" ? "◻️2d" : "🧊️3d";
const output = resolve(import.meta.dir, "🗑️generated", `fem-${dimension}d`);
const source = join(root, "✏️s/🔌️plugins/🏗️fem/🗿️artifacts", artifact, "🟦️.ts");
for (const [name, content] of emitTypeScriptDeclarations(source, root)) {
  const path = join(output, name);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
}
writeFileSync(join(output, "consumer.ts"), 'import * as artifact from "./🟦️.js";\nconst module: typeof artifact = artifact;\nvoid module;\n');
