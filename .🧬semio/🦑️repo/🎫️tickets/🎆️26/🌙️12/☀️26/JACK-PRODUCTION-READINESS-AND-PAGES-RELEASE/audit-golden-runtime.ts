import { createHash } from "node:crypto";
import { realpath, readFile, stat } from "node:fs/promises";
import { join } from "node:path";
const gen = join(import.meta.dirname, "🗑️generated");
const seal = await Bun.file(join(gen, "jack-golden-overlay-seal.json")).json();
const root = seal.overlay;
const jack = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/";
const test = jack + "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs";
const data = (await readFile(join(root, test), "utf8")).split("\n");
for (let i = 0; i < data.length; i++) if (/runtime_fixture_text|Command::new|sqlite_snapshot_jack_populated/.test(data[i])) console.log(`${i + 1}: ${data[i].trim()}`);
const bun = Bun.which("bun");
console.log(JSON.stringify({bun, bunReal: bun ? await realpath(bun) : null, bunBytes: bun ? (await stat(bun)).size : null, path: process.env.PATH}));
for (const name of ["public-oracle.mjs", "🔣️.json"]) {
  const file = join(root, jack, "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures", name);
  console.log(JSON.stringify({file, sha256: createHash("sha256").update(await readFile(file)).digest("hex"), real: await realpath(file)}));
}
