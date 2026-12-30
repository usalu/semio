/** 🗺️ Prints the shard folders of the three catalogue sweeps that hold the published assets of this ticket (or the slugs given as arguments): `$BUN shards-of.ts [slug...]`, one line per sweep.
 *
 * @see ./integration.md — the integration steps
 */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const STAFFAGE = resolve(import.meta.dir, "../../../../../../..", "🎓️teaching/🏛️architecture/🧍️staffage");
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const fixture = (name: string) => read(join(STAFFAGE, "🧫️fixtures", name, "🔣️.json"));
const { assetPathsFromFiles } = await import(join(STAFFAGE, "🔨️modules/🗂️catalog/📥️files/🟦️.ts"));
const { dealt, shardCountOf, packUnits, packUnitsStaged } = await import(join(STAFFAGE, "🧪️tests/🧰️support/🧩️shards/🟦️.ts"));
const { unitsOf, stagesOf } = await import(join(STAFFAGE, "🧪️tests/🧊️model-catalog/🧮️units/🟦️.ts"));

const entries: { folder: string }[] = await assetPathsFromFiles();
const published = new Set(read(join(STAFFAGE, "🗂️catalog/🔣️.json")).entries.map((entry: { id: string }) => entry.id));
const wanted = new Set<string>(process.argv.length > 2 ? process.argv.slice(2) : read(join(import.meta.dir, "assign.json")).map((row: { slug: string }) => row.slug).filter((slug: string) => published.has(slug)));
const holding = (shards: string[][], asset: (id: string) => string) => shards.flatMap((ids, index) => (ids.some((id) => wanted.has(asset(id))) ? [index + 1] : []));

const silhouette = shardCountOf(fixture("🧊️catalog-silhouette-budget"), entries.length);
console.log("catalog-silhouette", holding(Array.from({ length: silhouette }, (_, i) => dealt(entries, i, silhouette).map((entry: { folder: string }) => entry.folder)), (id) => id).join(" "));

const model = fixture("🧊️model-catalog-budget");
const units = unitsOf(fixture("🧊️model-catalog-plan").assets, model);
console.log("model-catalog", holding(packUnitsStaged(stagesOf(units, new Set(model.unsettled)), model), (id) => id.split("#")[0]!).join(" "));

const { catalog, catalogIds, authoredScales } = await import(join(STAFFAGE, "🧪️tests/🧰️support/🧊️three-views/🟦️.ts"));
const views = fixture("🧊️three-views-budget");
const viewUnits = (catalogIds() as string[]).flatMap((id) => (authoredScales(catalog([id])[0]) as number[]).map((scale) => ({ id: `${id}/${scale}`, seconds: views.measured[`${id}/${scale}`] ?? views.baseSeconds })));
console.log("three-views", holding(packUnits(viewUnits, views), (id) => id.split("/")[0]!).join(" "));
