import assert from "node:assert/strict";
import {Box3, CylinderGeometry, Quaternion, Vector3} from "three";

const fixture = await Bun.file(new URL("./pocket-hole-jig.json", import.meta.url)).json();
const vector = coordinates => new Vector3(...coordinates);
const bounds = ([min, max]) => new Box3(vector(min), vector(max));
const epsilon = 1e-8;

function evaluate(row) {
    const stock = bounds(row.stock);
    const center = vector(row.entry);
    const t = row.tool;
    const axis = new Vector3(0, 1, 0).applyAxisAngle(new Vector3(1, 0, 0), -t.angle);
    const rotation = new Quaternion().setFromUnitVectors(new Vector3(0, 1, 0), axis);
    const at = distance => center.clone().addScaledVector(axis, distance);
    const cylinder = (start, end, radius, caps = false) => {
        const height = caps ? 0 : end - start;
        const geometry = new CylinderGeometry(radius, radius, height, 256, 1, true);
        geometry.applyQuaternion(rotation);
        geometry.translate(...at((start + end) / 2));
        geometry.computeBoundingBox();
        return geometry.boundingBox;
    };
    if (stock.getSize(new Vector3()).toArray().some(length => length <= epsilon)) return "InvalidStock";
    if (t.pilotRadius >= t.pocketRadius || t.pocketRadius >= t.guideInside) return "InvalidTool";
    if (Math.abs(center.z - stock.max.z) > epsilon) return "OffTop";
    if (stock.max.z - stock.min.z + epsilon < t.minimumStock) return "ThinWeb";
    const shoulderRing = cylinder(t.shoulderDepth, t.shoulderDepth, t.pocketRadius, true);
    const verticalReach = shoulderRing.max.z - at(t.shoulderDepth).z;
    const lead = (verticalReach + t.web) / -axis.z;
    const main = cylinder(-lead, t.shoulderDepth, t.pocketRadius);
    const pilot = cylinder(t.shoulderDepth - t.pilotRadius, t.stopDepth, t.pilotRadius);
    const tipRing = cylinder(t.stopDepth, t.stopDepth, t.pilotRadius, true);
    const guide = cylinder(-t.guideNear - t.guideLength, -t.guideNear, t.guideOutside);
    const stop = -t.guideNear - t.guideLength;
    const collar = cylinder(stop - t.collarLength, stop, t.collarRadius);
    const travel = lead + t.stopDepth;
    const collarTravel = cylinder(stop - t.collarLength - travel, stop, t.collarRadius);
    const shaftTravel = cylinder(stop - travel, t.shoulderDepth, t.pocketRadius);
    const safeInterior = stock.clone().expandByScalar(-t.web);
    if (main.min.x < safeInterior.min.x || main.max.x > safeInterior.max.x
        || main.min.y < safeInterior.min.y || Math.min(main.min.z, pilot.min.z) < safeInterior.min.z) return "ThinWeb";
    if (shoulderRing.max.z > safeInterior.max.z || main.max.y > safeInterior.max.y) return "ExposedShoulder";
    if (tipRing.min.y < stock.max.y + epsilon) return "BlindPilot";
    if (Math.min(guide.min.z, collar.min.z) < stock.max.z + epsilon) return "InvalidTool";
    const pads = [-1, 1].map(side => {
        const x = center.x + side * t.padSpacing;
        const y = center.y - t.padOffset;
        return bounds([[x - t.padHalfWidth, y - t.padHalfLength, stock.max.z],
            [x + t.padHalfWidth, y + t.padHalfLength, stock.max.z + t.padHeight]]);
    });
    if (pads.some(pad => pad.min.x < safeInterior.min.x || pad.max.x > safeInterior.max.x
        || pad.min.y < safeInterior.min.y || pad.max.y > safeInterior.max.y)) return "UnsupportedPads";
    const models = [main, pilot, guide, collarTravel, shaftTravel, ...pads];
    if (row.occupied.map(bounds).some(obstacle => models.some(model => !model.clone().expandByScalar(-epsilon).intersect(obstacle).isEmpty()))) return "Occupied";
    if (row.expected) {
        assert(vector(row.expected.axis).distanceTo(axis) < 1e-12);
        assert(vector(row.expected.shoulder).distanceTo(at(t.shoulderDepth)) < 1e-12);
        assert(vector(row.expected.tip).distanceTo(at(t.stopDepth)) < 1e-12);
    }
    return "Accepted";
}

for (const row of fixture.cases) {
    const parent = row.from ? fixture.cases.find(entry => entry.id === row.from) : row;
    const input = {...parent, ...row, tool: {...parent.tool, ...row.tool}};
    assert.equal(evaluate(input), row.success ? "Accepted" : row.fault, row.id);
}
console.log("Passed " + fixture.cases.length + " neutral pocket-hole jig cases with Three.js meshes.");
