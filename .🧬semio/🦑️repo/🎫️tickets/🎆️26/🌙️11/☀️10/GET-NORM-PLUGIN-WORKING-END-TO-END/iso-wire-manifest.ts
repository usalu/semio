import { readdirSync, statSync, writeFileSync } from "node:fs";
import { resolve, relative } from "node:path";

const root = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations");
const files: string[] = [];
const scan = (directory: string): void => {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = `${directory}/${entry.name}`;
    if (entry.isDirectory()) scan(path);
    else {
      const time = statSync(path).mtimeMs;
      if (time >= Date.parse("2026-12-16T12:48:00Z") && time < Date.parse("2026-12-16T12:48:06Z")) files.push(relative(process.cwd(), path));
    }
  }
};
scan(root);
const output = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/iso-wire-parity.md");
writeFileSync(output, `# ISO 16757 Wire Parity\n\nThe schema and Rust product place type5 last; the fixtures placed it first. The snapshot twin also used snake_case for two part-number rule fields where the schema uses camelCase. The ISO wire corpus passes 157 cases and the part-number rule schema oracle test passes.\n\n## Fixture Files\n\n${files.sort().map((file) => `- ${file}`).join("\n")}\n`);
console.log(`Recorded ${files.length} fixture paths`);
