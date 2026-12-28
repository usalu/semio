/** 🔮️ Writes the `expected` member of every composite case from the oracles. */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const composite = join(import.meta.dir, "../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🧩️composite");
const { hierarchy, model, shape } = await import(join(composite, "🧪️tests/🔮️oracle/🟦️.ts"));
const path = join(composite, "🧫️fixtures/🔣️.json");
const fixture = JSON.parse(readFileSync(path, "utf8"));
for (const row of fixture.hierarchy) row.expected = hierarchy(fixture, row);
for (const row of fixture.models) row.expected = await model(fixture, row);
for (const row of fixture.shapes) row.expected = shape(row);
writeFileSync(path, JSON.stringify(fixture, null, 1) + "\n");
console.log(JSON.stringify(fixture.models.map((row: any) => [row.name, row.expected])));
