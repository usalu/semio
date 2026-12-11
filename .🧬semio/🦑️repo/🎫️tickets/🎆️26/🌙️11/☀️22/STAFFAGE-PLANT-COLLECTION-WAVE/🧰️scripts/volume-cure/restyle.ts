/** 🧹 Writes a catalog file again with the `vertices` and `triangles` of its solids on one line each, as the catalog keeps them, and nothing else changed: the document read back must equal the one read before, else nothing is written. For files that an earlier cure wrote with every number on its own line (three times the size). Usage: bun restyle.ts <slug>...
 * @see ./lib.ts */
import { readFileSync, writeFileSync } from "node:fs";
import { catalogFile, read, serialise } from "./lib.ts";

for (const slug of process.argv.slice(2)) {
  const file = catalogFile(slug);
  const { doc, indent, text } = read(file);
  if (indent.inline !== "none") { console.log(`${slug}: already keeps its arrays on one line (${indent.inline})`); continue; }
  const next = serialise(doc, { indent: indent.indent, inline: "mesh" });
  if (JSON.stringify(JSON.parse(next)) !== JSON.stringify(doc)) throw new Error(`${slug}: the restyled text is another document`);
  if (readFileSync(file, "utf8") !== text) throw new Error(`${slug}: the file changed while it was read`);
  writeFileSync(file, next);
  console.log(`${slug}: ${text.length} -> ${next.length} characters`);
}
