const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require(path.resolve("node_modules/ajv"));
const { Box3, Vector3 } = require(path.resolve("node_modules/three"));
const editor = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const read = file => JSON.parse(fs.readFileSync(path.join(editor, file), "utf8"));
const schema = read("🎭️modes/✏️edit/🛠️tools/🪺️nest/🧬️schema/🔣️.json");
const fixture = read("🧪️tests/🧫️fixtures/🔣️run-report.json");
const held = fixture.heldBox;
const origin = new Vector3(...held.translation);
const part = new Box3(origin, origin.clone().add(new Vector3(...held.size)));
const volume = box => box.getSize(new Vector3()).toArray().reduce((total, length) => total * length, 1);
const intersection = size => part.clone().intersect(new Box3(new Vector3(), new Vector3(...size)));
assert.equal(volume(part), held.total);
assert.equal(volume(intersection(held.targetSize)), held.inside);
assert.equal(volume(intersection([held.retargetWidth, ...held.targetSize.slice(1)])), held.retargetInside);

const validate = new Ajv({ strict: false }).compile(schema);
const instance = { partId: held.partId, copy: held.copy };
const [x, y, z] = held.translation;
const [qx, qy, qz, qw] = held.quaternion;
const view = {
  phase: "constructing", live: [{ ...instance, containerId: "bin", containerCopy: 0, pose: { x, y, z, qx, qy, qz, qw }, pinned: false }], best: [],
  placed: fixture.bestPlaced, unplaced: fixture.bestUnplaced, utilisation: 0, usedContainers: fixture.usedContainers, height: 0, iterations: 0, workUnits: 0,
  history: [], unplacedKeys: [], overlapping: [], containers: [], sequence: [], conflicts: [],
  packedVolume: fixture.packed, targetVolume: fixture.target, heldBoxVolumes: [{ instance, measurement: { kind: "exact", volume: held.inside }, total: held.total }],
};
const sourceRevision = Array(32).fill(42);
assert(validate({ ...view, sourceRevision }), JSON.stringify(validate.errors));
assert(!validate({ ...view, sourceRevision: sourceRevision.slice(1) }));
assert(!validate({ ...view, sourceRevision: Array(32).fill(256) }));
assert(validate(view), JSON.stringify(validate.errors));
assert(validate({ ...view, heldBoxVolumes: [] }), JSON.stringify(validate.errors));
const checkMeasurement = (measurement, overrides = {}) => validate({ ...view, heldBoxVolumes: [{ instance, measurement, total: held.total, ...overrides }] });
for (const { measurement, expected } of fixture.heldVolumeReports) {
  assert(checkMeasurement(measurement), JSON.stringify(validate.errors));
  if (measurement.kind === "bounds") {
    const digits = measurement.upper < 1 ? 3 : 0;
    const floor = new Intl.NumberFormat("en", { minimumFractionDigits: digits, maximumFractionDigits: digits, roundingMode: "floor", useGrouping: false });
    const ceil = new Intl.NumberFormat("en", { minimumFractionDigits: digits, maximumFractionDigits: digits, roundingMode: "ceil", useGrouping: false });
    const total = new Intl.NumberFormat("en", { minimumFractionDigits: 2, maximumFractionDigits: 2, useGrouping: false });
    const range = `${floor.format(measurement.lower)}–${ceil.format(measurement.upper)} / ${total.format(held.total)} mm³`;
    assert.equal(expected.en, `${range} (bounds)`);
    assert.equal(expected.de, `${range} (Grenzen)`);
  }
}
assert(!checkMeasurement({ kind: "exact", volume: -1 }));
assert(!checkMeasurement({ kind: "exact", volume: 0 }, { total: 0 }));
assert(!checkMeasurement({ kind: "exact", volume: 0 }, { instance: { ...instance, copy: -1 } }));
assert(!checkMeasurement({ kind: "bounds", lower: 2 }));
assert(!checkMeasurement({ kind: "bounds", lower: 2, upper: -2 }));
assert(!checkMeasurement({ kind: "bounds", lower: 2, upper: 3, volume: 2.5 }));
assert(!checkMeasurement({ kind: "unavailable", volume: 0 }));
const waitingFixture = JSON.parse(fs.readFileSync(path.join(editor, "..", "👁️viewer/🖼️scene/🎨️paint/🧪️tests/🧫️fixtures/waiting-drag-pose.json"), "utf8"));
const waitingDrag = { key: waitingFixture.key, position: waitingFixture.heldPosition };
assert(validate({ ...view, waitingDrag: [waitingDrag] }), JSON.stringify(validate.errors));
assert(!validate({ ...view, waitingDrag: [{ ...waitingDrag, position: [1, 2] }] }));
assert(!validate({ ...view, waitingDrag: [{ ...waitingDrag, key: { ...waitingDrag.key, copy: -1 } }] }));
console.log("Three.js box clipping and Ajv held-volume and waiting-pose schemas passed.");
