/** 🪶️ Leaves the optional programs out of a clone's prepared stdio-xlsx session, so the site neither ships nor requests them: `trim-session.ts <clone>` */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const clone = process.argv[2]!, file = join(clone, ".cache/b/p/m/browser/prototype/sessions/stdio-xlsx/🎮️playground-session/🟦️.ts");
const { OPTIONAL_XLSX_PROGRAMS } = await import(join(clone, "✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🧩️session-catalog/🟦️.ts"));
const { PLAYGROUND_SESSION } = await import(file);
const kept = PLAYGROUND_SESSION.plugins
  .filter((row: { pluginId: string }) => !OPTIONAL_XLSX_PROGRAMS.includes(row.pluginId))
  .map((row: { dependencies: { pluginId: string }[] }) => ({ ...row, dependencies: row.dependencies.filter((edge) => !OPTIONAL_XLSX_PROGRAMS.includes(edge.pluginId)) }));
const source = readFileSync(file, "utf8"), block = /\n\tplugins: \[\n[\s\S]*\n\t\],\n/u;
if (!block.test(source)) throw new Error("Prepared session lacks its program list");
writeFileSync(file, source.replace(block, () => `\n\tplugins: [\n${kept.map((row: unknown) => `\t${JSON.stringify(row)},`).join("\n")}\n\t],\n`));
console.log("programs", kept.map((row: { pluginId: string }) => row.pluginId).join(" "));
