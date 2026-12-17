const fs = require("node:fs");
const path = require("node:path");
const Ajv = require("ajv/dist/2020");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "gis-semantic-history-vectors.json"), "utf8"));
const ajv = new Ajv({strict: false});
for (const row of fixture.vectors) {
  const matching = {type: "object", required: ["label"], properties: {label: {const: fixture.label}}};
  const schema = {type: "array", minItems: row.count, maxItems: row.count, items: {type: "object", if: matching, then: {required: ["lon", "lat"], properties: {lon: {const: fixture.coordinates[0]}, lat: {const: fixture.coordinates[1]}}}}, contains: matching, minContains: row.present ? 1 : 0, maxContains: row.present ? 1 : 0};
  const actual = ajv.validate(schema, row.positions);
  if (actual !== row.valid) throw Error(row.name);
}
console.log(`Ajv semantic vectors: ${fixture.vectors.length} passed`);

for (const row of fixture.inferenceDiscovery) {
  const map = row.kind === "s.gis.gismap";
  const declared = {
    type: "array", items: {type: "object"},
    contains: {type: "object", required: ["artifactKind"], properties: {artifactKind: {const: row.kind}}},
    minContains: map ? 1 : 0, maxContains: map ? 1 : 0,
  };
  if (map) declared.items.if = declared.contains;
  if (map) declared.items.then = {
    required: ["owner", "inferenceSchema"],
    properties: {owner: {const: "gis"}, inferenceSchema: {const: "s.gis.gismap.inference"}},
  };
  const schema = {
    type: "object", required: ["declared"],
    properties: {declared, nextCursor: {enum: ["", null]}},
  };
  const actual = ajv.validate(schema, row.listing) ? (map ? "s.gis.gismap.inference" : null) : "refused";
  if (actual !== row.expected) throw Error(row.name);
}
console.log(`Ajv inference discovery vectors: ${fixture.inferenceDiscovery.length} passed`);
