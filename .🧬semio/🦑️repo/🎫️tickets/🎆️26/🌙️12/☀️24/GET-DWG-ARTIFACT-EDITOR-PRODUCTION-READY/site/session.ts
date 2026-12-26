/** 🎮️ Writes the playground session and catalog of the DWG variant from the copy's descriptors. `repo <this file> <copy> <variant> [--check]` */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const [copyArgument, variant] = process.argv.slice(2), check = process.argv.includes("--check");
const copy = resolve(copyArgument!), registry = `${copy}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry`;
const { generatePluginRegistry } = await import(`${registry}/🔎️discovery/🟦️.ts`);
const { generatePlaygroundRegistry } = await import(`${registry}/🎮️playground/🔎️discovery/🟦️.ts`);
const { playgroundSessionPublicationV1, buildPlaygroundSession } = await import(`${registry}/🎮️playground/🧭️session/🟦️.ts`);
const { playgroundSessionsRootV1 } = await import(`${copy}/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts`);
const directory = join(playgroundSessionsRootV1(copy, "release"), variant!);
if (check) { console.log(`session folder ${directory}`); process.exit(0); }

const options = { filterPlaygroundPlugin: "stdio-cad" }, projection = { entries: generatePluginRegistry(copy, options), playgrounds: generatePlaygroundRegistry(copy, options) };
const session = buildPlaygroundSession(variant, projection);
if (!projection.playgrounds.some((row: { variant: string }) => row.variant === variant)) throw Error(`no playground row ${variant}`);
if (session.plugins.map((row: { pluginId: string }) => row.pluginId).sort().join() !== "stdio,stdio-cad") throw Error(`unexpected session: ${JSON.stringify(session.plugins)}`);
for (const file of playgroundSessionPublicationV1(variant, projection)) {
  mkdirSync(dirname(join(directory, file.path)), { recursive: true });
  writeFileSync(join(directory, file.path), file.text);
}
console.log(`session ${variant}: ${session.plugins.length} plugins in ${directory}`);
