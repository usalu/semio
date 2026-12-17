import assert from "node:assert/strict";
import { Box3, BoxGeometry, Vector3 } from "three";

const fixture = await Bun.file(new URL("./drum-planer-pass.json", import.meta.url)).json();
const tol = 1e-9;
const aabb = (min, max) => new Box3(new Vector3(...min), new Vector3(...max));
const solid = gap => gap.getSize(new Vector3()).toArray().every(value => Number.isFinite(value) && value > tol);
const positive = values => values.every(value => Number.isFinite(value) && value > tol);

function covers(low, high, intervals) {
    const ordered = intervals.toSorted((a, b) => a[0] - b[0]);
    let cursor = low;
    for (const [from, to] of ordered) {
        if (to < cursor - tol) continue;
        if (from > cursor + tol) return false;
        cursor = Math.max(cursor, to);
        if (cursor >= high - tol) return true;
    }
    return false;
}

function hostBoxVolume(box) {
    const size = box.getSize(new Vector3());
    const geometry = new BoxGeometry(size.x, size.y, size.z);
    const indices = geometry.getIndex();
    const points = geometry.getAttribute("position");
    let volume = 0;
    const a = new Vector3(), b = new Vector3(), c = new Vector3();
    for (let i = 0; i < indices.count; i += 3) {
        a.fromBufferAttribute(points, indices.getX(i));
        b.fromBufferAttribute(points, indices.getX(i + 1));
        c.fromBufferAttribute(points, indices.getX(i + 2));
        volume += a.dot(b.cross(c)) / 6;
    }
    geometry.dispose();
    return Math.abs(volume);
}

function check(row) {
    const { stock, certifiedTimber, feed: [start, end], tool, kind, occupied } = row;
    const {
        radius, width, depth, travel, remainingWeb, maximumDepth, axisX, bedHalfWidth,
    } = tool;
    const shape = aabb(...stock);
    const [min, max] = stock;
    if (!certifiedTimber || !solid(shape) || !positive([radius, width, depth, travel, remainingWeb, maximumDepth, bedHalfWidth])
        || ![start, end, axisX].every(Number.isFinite) || depth >= radius || depth > maximumDepth
        || max[2] - min[2] < depth + remainingWeb || end - start > travel
        || min[0] < axisX - Math.min(width / 2, bedHalfWidth)
        || max[0] > axisX + Math.min(width / 2, bedHalfWidth)) return;

    const chord = Math.sqrt(radius ** 2 - (radius - depth) ** 2);
    const [near, far] = [min[1] - chord, max[1] + chord];
    if (start > near - tol || end < far + tol) return;

    const top = kind === "thicknesser";
    const faceZ = top ? max[2] - depth : min[2] + depth;
    const centerZ = faceZ + (top ? radius : -radius);
    const sweep = ([loX, hiX], [loY, hiY], [loZ, hiZ]) =>
        aabb([loX, start + loY, loZ], [hiX, end + hiY, hiZ]);
    const lateral = extent => [axisX - extent, axisX + extent];
    const cutter = sweep(lateral(width / 2), [-radius, radius], [centerZ - radius, centerZ + radius]);
    let fixtureParts;
    if (top) {
        const { baseSupport, rollerOffsets, rollerRadius, rollerWidth, rollerTravel, hoodClearance,
            hoodHeight, hoodWidth, hoodLength } = tool;
        const [back, front] = rollerOffsets;
        if (!positive([baseSupport, rollerRadius, rollerWidth, rollerTravel, hoodClearance, hoodHeight, hoodWidth, hoodLength])
            || !rollerOffsets.every(Number.isFinite) || back >= 0 || front <= 0 || depth > rollerTravel
            || baseSupport < Math.max(-back, front) + rollerRadius || min[0] < axisX - rollerWidth / 2
            || max[0] > axisX + rollerWidth / 2
            || !covers(near, far, rollerOffsets.map(offset => [min[1] - offset, max[1] - offset]))
            || hoodHeight < centerZ + radius - max[2] || hoodWidth <= Math.max(width, rollerWidth)
            || hoodLength < 2 * radius) return;

        const rollers = rollerOffsets.map((offset, index) => {
            const contactZ = index === 0 ? faceZ : max[2];
            return sweep(lateral(rollerWidth / 2), [offset - rollerRadius, offset + rollerRadius], [contactZ, contactZ + 2 * rollerRadius]);
        });
        const [hoodLeft, hoodRight] = lateral(hoodWidth / 2);
        const [innerLeft, innerRight] = lateral(Math.max(rollerWidth, width) / 2);
        const rim = [max[2] + hoodClearance, max[2] + hoodHeight + hoodClearance];
        const hoodY = [-hoodLength / 2, hoodLength / 2];
        const hood = [
            sweep([hoodLeft, innerLeft], hoodY, rim),
            sweep([innerRight, hoodRight], hoodY, rim),
            sweep([hoodLeft, hoodRight], hoodY, [max[2] + hoodHeight, max[2] + hoodHeight + hoodClearance]),
        ];
        fixtureParts = [...rollers, ...hood, sweep(lateral(bedHalfWidth), [-baseSupport, baseSupport], [min[2] - .008, min[2]])];
    } else {
        const { tableClearance, tableLengths, minimumSupport, fenceX, fenceThickness, fenceHeight,
            guardOverhang, guardHeight, guardLength } = tool;
        const [back, front] = tableLengths;
        const tableThickness = .008;
        const throat = Math.sqrt(radius ** 2 - Math.max(radius - depth - tableThickness, 0) ** 2);
        const [left, right] = lateral(width / 2);
        if (!positive([tableClearance, back, front, minimumSupport, fenceThickness, fenceHeight, guardOverhang, guardHeight, guardLength])
            || !Number.isFinite(fenceX) || Math.abs(fenceX - max[0]) > tol || tableClearance <= throat + tol
            || fenceX + fenceThickness < right
            || Math.min(back, front) - tableClearance < minimumSupport || guardLength < 2 * radius
            || !covers(near, far, [
                [min[1] + minimumSupport - front, max[1] - minimumSupport - tableClearance],
                [min[1] + minimumSupport + tableClearance, max[1] - minimumSupport + back],
            ])) return;

        const fence = sweep([fenceX, fenceX + fenceThickness], [-back, front], [min[2], max[2] + fenceHeight]);
        const guard = [
            sweep([left - guardOverhang, min[0]], [-guardLength / 2, guardLength / 2], [min[2], faceZ + guardHeight]),
        ];
        const tables = [
            sweep(lateral(bedHalfWidth), [-back, -tableClearance], [faceZ - tableThickness, faceZ]),
            sweep(lateral(bedHalfWidth), [tableClearance, front], [min[2] - tableThickness, min[2]]),
        ];
        fixtureParts = [fence, ...guard, ...tables];
    }
    const envelopes = [cutter, ...fixtureParts];
    if (!envelopes.every(solid) || occupied.some(bounds => {
        const piece = aabb(...bounds);
        if (!solid(piece)) return true;
        const clearance = piece.expandByScalar(tol);
        return envelopes.some(component => component.intersectsBox(clearance));
    })) return;

    const remaining = top ? aabb(min, [max[0], max[1], faceZ]) : aabb([min[0], min[1], faceZ], max);
    const volume = hostBoxVolume(remaining);
    return { faceZ, remaining: volume, removed: hostBoxVolume(shape) - volume };
}

for (const row of fixture.cases) {
    const parent = row.from ? fixture.cases.find(entry => entry.id === row.from) : row;
    const output = check({ ...parent, ...row, tool: { ...parent.tool, ...row.tool } });
    assert.equal(Boolean(output), row.accepted, row.id);
    if (!output) continue;
    for (const key of ["faceZ", "remaining", "removed"]) {
        assert(Math.abs(output[key] - row.expected[key]) < 1e-8, row.id + " " + key);
    }
}
console.log(`Three.js verified ${fixture.cases.length} distinct planer-machine cases`);

