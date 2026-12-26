/** 🎮️ Writes the lowpoly playground session from the generated catalog of the checkout in the current folder. */
import { mkdirSync, renameSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { readRequiredCatalogProjectionV1 } from "@semio-tech/plugin-registry/catalog-view";
import { playgroundSessionPublicationV1 } from "@semio-tech/plugin-registry/playground/session";

const root = process.cwd();
const variant = "lowpoly";
const mode = process.argv[2];
if (mode !== "prototype" && mode !== "release") throw Error("mode must be prototype or release");
const projection = readRequiredCatalogProjectionV1(process.env.LOWPOLY_CATALOG || join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"));
if (!projection.entries.some(entry => entry.pluginId === variant)) throw Error("The generated catalog holds no lowpoly plugin: its descriptor is older than the host");
for (const row of playgroundSessionPublicationV1(variant, projection)) {
  const file = join(root, ".cache/b/p/m/browser", mode, "sessions", variant, row.path);
  mkdirSync(dirname(file), { recursive: true });
  const temporary = `${file}.tmp-${process.pid}`;
  writeFileSync(temporary, row.text, { flag: "wx" });
  renameSync(temporary, file);
}
