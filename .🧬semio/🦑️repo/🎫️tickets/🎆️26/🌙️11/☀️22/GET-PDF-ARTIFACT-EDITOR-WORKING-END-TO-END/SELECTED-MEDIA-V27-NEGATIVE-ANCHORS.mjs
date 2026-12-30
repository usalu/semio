// 🧪️ Keeps the future-version rejection hostile after the current pin reaches 27.
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const edits = [
  {
    file: "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧪️tests/🧫️fixtures/🧬️catalog-publication/🔣️.json",
    from: '"id": "future-app-channel-version",\n      "change": "protocol",\n      "appChannelVersion": 27,',
    to: '"id": "future-app-channel-version",\n      "change": "protocol",\n      "appChannelVersion": 28,',
  },
  {
    file: "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📇️consumers/🔣️.json",
    from: '"path": "🔨️modules/🔌️plugin/📇️registry/🧪️tests/🧫️fixtures/🧬️catalog-publication/🔣️.json",\n      "occurrences": 3,\n      "hostileValues": [\n        23,\n        27',
    to: '"path": "🔨️modules/🔌️plugin/📇️registry/🧪️tests/🧫️fixtures/🧬️catalog-publication/🔣️.json",\n      "occurrences": 3,\n      "hostileValues": [\n        23,\n        28',
  },
  {
    file: "🌎️hub/🔖️channel-version/📇️consumers.json",
    from: '"path": "🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️mixed-bundle/🧪️tests/🔣️.json",\n      "occurrences": 1,',
    to: '"path": "🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️mixed-bundle/🧪️tests/🔣️.json",\n      "occurrences": 2,',
  },
];

const updates = [];
for (const { file, from, to } of edits) {
  const target = join(process.cwd(), file);
  const text = await readFile(target, "utf8");
  if (text.split(from).length !== 2) throw Error(`negative control anchor is not unique: ${file}`);
  updates.push([target, text.replace(from, to)]);
}
if (process.argv.includes("--apply")) for (const [file, text] of updates) await writeFile(file, text);
else console.log("validated future-version negative controls and census correction; no files changed");
