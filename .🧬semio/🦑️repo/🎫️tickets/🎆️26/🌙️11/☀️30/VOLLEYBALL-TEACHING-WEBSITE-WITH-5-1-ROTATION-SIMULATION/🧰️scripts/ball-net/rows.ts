/** 📋️ Validates the manifest rows of catalog objects against their asset files (`validateManifest` on a manifest reduced to these rows) and prints the total power of each asset.
 * Run: `repo tools exec bun -- <this file> <asset-id> [<asset-id> …]`; exit code 1 when a row has issues. Nothing is written.
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { validateManifest } = await import(join(S, "🔨️modules/🗂️catalog/🟦️.ts"));
const { totalPowerW } = await import(join(S, "🔨️modules/🌡️thermal/⚡️power/🟦️.ts"));
const ids = process.argv.slice(2);
const manifest = JSON.parse(readFileSync(join(S, "🗂️catalog/🔣️.json"), "utf8"));
const assets = ids.map((id) => JSON.parse(readFileSync(join(S, "🗂️catalog/🪑️objects", id, "🔣️.json"), "utf8")).asset);
const reduced = { ...manifest, collections: [], entries: manifest.entries.filter((entry: { id: string }) => ids.includes(entry.id)) };
const issues = validateManifest(reduced, assets) as { code: string; path: string; message: { en: string } }[];
for (const asset of assets) console.log(asset.id, "power", totalPowerW(asset), "W", "row", reduced.entries.some((entry: { id: string }) => entry.id === asset.id));
for (const issue of issues) console.log(`  ${issue.code} ${issue.path}: ${issue.message.en}`);
console.log(issues.length === 0 ? "✓ rows valid" : `✗ ${issues.length} issues`);
process.exit(issues.length === 0 ? 0 : 1);
