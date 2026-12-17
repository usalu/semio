import assert from "node:assert/strict";
import {Box3, Vector3} from "three";

const fixture = await Bun.file(new URL("./palletizer-layer.json", import.meta.url)).json();
const epsilon = 1e-8;
const vector = values => new Vector3(...values);
const box = ([min, max]) => new Box3(vector(min), vector(max));
const size = value => value.getSize(new Vector3());
const spans = (parent, child, axes) => axes.every(axis => parent.min[axis] <= child.min[axis] + epsilon
    && child.max[axis] <= parent.max[axis] + epsilon);
const intersects = (a, b) => size(a.clone().intersect(b)).toArray().every(edge => edge > epsilon);
const volume = a => size(a).toArray().reduce((x, y) => x * y, 1);

function evaluate(input) {
    const source = box(input.source);
    const pickup = box(input.pickup);
    const pallet = box(input.pallet);
    const reach = box(input.machine.reach);
    const t = input.machine;
    if (input.mass <= 0 || !Number.isFinite(input.mass) || intersects(pickup, pallet) || intersects(source, pallet)) return "InvalidSetup";
    if (input.mass > t.maximumMass) return "Overweight";
    const sourceCenter = source.getCenter(new Vector3());
    sourceCenter.z = source.min.z;
    const goal = new Vector3(...input.destination, pallet.max.z);
    const extent = size(source);
    const destination = source.clone().translate(goal.clone().sub(sourceCenter));
    if (Math.abs(source.min.z - pickup.max.z) > epsilon || !spans(pickup, source, ["x", "y"])
        || !spans(pallet, destination, ["x", "y"])) return "UnsupportedLayer";
    if (extent.x + 2 * t.releaseGap > t.maxOpening || t.jawLength > extent.y || t.jawElevation + t.jawHeight > extent.z) return "GripLimit";
    if (destination.max.z - pallet.min.z > t.maximumStack || t.liftZ <= Math.max(source.min.z, pallet.max.z) + t.clearance) return "Unreachable";

    const jawDimensions = new Vector3(t.jawThickness, t.jawLength, t.jawHeight);
    const jawCenterZ = t.jawElevation + t.jawHeight / 2;
    const headSize = new Vector3(2 * t.headHalf[0], 2 * t.headHalf[1], t.headHeight);
    const onTool = (base, open) => {
        const shift = (extent.x + t.jawThickness) / 2 + (open ? t.releaseGap : 0);
        const pads = [-shift, shift].map(x => new Box3().setFromCenterAndSize(
            base.clone().add(new Vector3(x, 0, jawCenterZ)), jawDimensions));
        const head = new Box3().setFromCenterAndSize(
            base.clone().add(new Vector3(0, 0, extent.z + t.headClearance + t.headHeight / 2)), headSize);
        return [...pads, head];
    };

    const loft = point => new Vector3(point.x, point.y, t.liftZ);
    const frames = [loft(sourceCenter), sourceCenter, loft(sourceCenter), loft(goal), goal, loft(goal)];
    const states = [true, false, false, false, true];
    const swept = [];
    for (const local of [sourceCenter, goal]) {
        const open = onTool(local, true);
        const closed = onTool(local, false);
        swept.push(...open.slice(0, 2).map((part, i) => part.union(closed[i])));
    }
    for (let index = 0; index < states.length; index++) {
        const from = onTool(frames[index], states[index]);
        const to = onTool(frames[index + 1], states[index]);
        swept.push(...from.map((part, i) => part.union(to[i])));
        if (!states[index]) {
            const start = source.clone().translate(frames[index].clone().sub(sourceCenter));
            const end = source.clone().translate(frames[index + 1].clone().sub(sourceCenter));
            swept.push(start.union(end));
        }
    }
    if (!swept.every(part => spans(reach, part, ["x", "y", "z"]))) return "Unreachable";
    if (swept.some(part => intersects(part, pickup) || intersects(part, pallet))) return "Obstructed";
    if (input.occupied.map(box).some(obstacle => swept.some(part => intersects(part.clone().expandByScalar(t.clearance), obstacle)))) return "Obstructed";
    assert(Math.abs(volume(source) - volume(destination)) < 1e-12);
    assert(destination.min.distanceTo(vector(input.expected[0])) < 1e-12);
    assert(destination.max.distanceTo(vector(input.expected[1])) < 1e-12);
    return "Accepted";
}

for (const row of fixture.cases) {
    const parent = row.from ? fixture.cases.find(entry => entry.id === row.from) : row;
    const input = {...parent, ...row, machine: {...parent.machine, ...row.machine}};
    assert.equal(evaluate(input), row.success ? "Accepted" : row.fault, row.id);
}
console.log("Passed " + fixture.cases.length + " neutral palletizer cases with Three.js Box3 sweeps.");
