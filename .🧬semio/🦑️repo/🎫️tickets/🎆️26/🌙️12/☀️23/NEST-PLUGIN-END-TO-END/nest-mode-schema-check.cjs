const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require(path.resolve("node_modules/ajv"));
const root = path.join("✏️s", "🔌️plugins", "🪺️nest", "🗿️artifacts");
const facet = path.join("🏅️standards", "🔖️1", "🪆️subsets", "✳️any", "🧬️schema", "📸️snapshot", "🔣️.json");
const read = (artifact) => JSON.parse(fs.readFileSync(path.join(root, artifact, facet), "utf8"));
const ajv = new Ajv({ strict: false, validateFormats: false });
const planar = ajv.compile(read("◻️2d"));
const spatial = ajv.compile(read("🧊️3d"));
const planarDocument = {
  parts: [],
  stock: [],
  placements: [],
  rules: {
    spacing: 0, kerf: 0, objective: "MinimiseCount", partInHole: true,
    commonLine: false, guillotine: false, startCorner: "BottomLeft", seed: 0,
    searchLanes: 6, curveTolerance: 0.025,
    linear: {
      curve: [[0, 0], [4, 0], [4, 6]],
      elements: [{ partId: "beam", copy: 0, start: [0, 0], end: [3, 0] }],
      gap: 0
    }
  }
};
const spatialDocument = {
  parts: [],
  containers: [],
  placements: [],
  rules: {
    clearance: 0, objective: "SubsetSum", minSupportRatio: 0.8, gravity: true,
    lifoUnload: false, noInterlocking: false, cavityNesting: false, seed: 0,
    targetVolume: 12, searchLanes: 3, stallRounds: 8
  }
};
assert.equal(planar(planarDocument), true, JSON.stringify(planar.errors));
assert.equal(spatial(spatialDocument), true, JSON.stringify(spatial.errors));
for (const [validate, document, rule] of [
  [planar, planarDocument, {searchLanes: 0}],
  [planar, planarDocument, {curveTolerance: 0}],
  [planar, planarDocument, {linear: {...planarDocument.rules.linear, curve: [[0, 0]]}}],
  [spatial, spatialDocument, {targetVolume: undefined}],
  [spatial, spatialDocument, {targetVolume: 0}],
  [spatial, spatialDocument, {searchLanes: 17}],
  [spatial, spatialDocument, {stallRounds: 10001}]
]) {
  const invalid = {...document, rules: {...document.rules, ...rule}};
  assert.equal(validate(invalid), false, JSON.stringify(rule));
}
console.log("Ajv accepted both configured snapshots and rejected all seven invalid configurations.");

const liveFacet = path.join(root, "🧊️3d", "🏅️standards", "🔖️1", "🪆️subsets", "✳️any", "✏️editor", "🎭️modes", "✏️edit", "🛠️tools", "🪺️nest", "🧬️schema", "🔣️.json");
const previewSchema = JSON.parse(fs.readFileSync(liveFacet, "utf8"));
const live = ajv.compile(previewSchema);
const payload = Object.fromEntries(previewSchema.required.map(key => [
  key,
  key === "phase" ? "constructing" : previewSchema.properties[key].type === "array" ? [] : 0,
]));
assert.equal(live({...payload, packedVolume: 12, targetVolume: 12}), true, JSON.stringify(live.errors));
assert.equal(live({...payload, packedVolume: -1, targetVolume: 12}), false);
assert.equal(live({...payload, packedVolume: 12, targetVolume: 0}), false);
console.log("Ajv validated the live Subset Sum volume payload and rejected invalid volumes.");
