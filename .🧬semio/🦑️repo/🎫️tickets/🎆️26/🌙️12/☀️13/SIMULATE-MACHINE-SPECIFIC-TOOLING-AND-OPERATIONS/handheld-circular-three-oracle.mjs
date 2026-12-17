import assert from "node:assert/strict";
import { Box3, ExtrudeGeometry, Shape, Vector3 } from "three";

const fixture = await Bun.file(new URL("./handheld-circular-crosscut.json", import.meta.url)).json();
const tolerance = 1e-9;
const aabb = (min, max) => new Box3(new Vector3(...min), new Vector3(...max));
const valid = ([min, max]) => min.every((value, i) => Number.isFinite(value) && Number.isFinite(max[i]) && max[i] > value + tolerance);

function outlineVolume(points, length) {
    const section = new Shape();
    for (const [index, [x, z]] of points.entries()) {
        if (index === 0) section.moveTo(x, z);
        else section.lineTo(x, z);
    }
    section.closePath();
    const geometry = new ExtrudeGeometry(section, { depth: length, bevelEnabled: false });
    const data = geometry.getAttribute("position");
    let volume = 0;
    const a = new Vector3();
    const b = new Vector3();
    const c = new Vector3();
    for (let i = 0; i < data.count; i += 3) {
        a.fromBufferAttribute(data, i);
        b.fromBufferAttribute(data, i + 1);
        c.fromBufferAttribute(data, i + 2);
        volume += a.dot(b.cross(c)) / 6;
    }
    geometry.dispose();
    return Math.abs(volume);
}

function check(row) {
    const { stock, certifiedTimber, station, feed: [start, end], settings, occupied } = row;
    const {
        radius, kerf, exposure, tilt, travel, minSide, shoeLength, shoeWidth, shoeThickness, slotLength,
        slotWidth, minShoeBearing, guardThickness, guardStartZ, guardHalfWidth, motorSize, motorOffset,
    } = settings;
    if (!certifiedTimber || !valid(stock) || ![station, start, end, tilt, ...motorOffset].every(Number.isFinite)
        || ![radius, kerf, exposure, travel, minSide, shoeLength, shoeWidth, shoeThickness, slotLength, slotWidth,
            minShoeBearing, guardThickness, guardStartZ, guardHalfWidth, ...motorSize].every(value => Number.isFinite(value) && value > tolerance)
        || tilt < 0 || tilt > Math.PI / 4 || exposure >= radius || end - start > travel) return;

    const [min, max] = stock;
    const [sin, cos] = [Math.sin(tilt), Math.cos(tilt)];
    const half = kerf / 2;
    const spindleOffset = radius - exposure;
    const centerX = station - spindleOffset * sin;
    const centerZ = max[2] + spindleOffset * cos;
    const depth = max[2] - min[2];
    const nearRimOffset = spindleOffset - half * sin / cos;
    const farRimOffset = spindleOffset + (depth + half * sin) / cos;
    if (farRimOffset >= radius - tolerance) return;
    const approach = Math.sqrt(radius ** 2 - Math.max(nearRimOffset, 0) ** 2);
    if (start + approach > min[1] - tolerance || end - approach < max[1] + tolerance) return;

    const topLeft = station - half / cos;
    const topRight = station + half / cos;
    const bottomLeft = topLeft + depth * sin / cos;
    const bottomRight = topRight + depth * sin / cos;
    if (topLeft - min[0] < minSide || max[0] - bottomRight < minSide) return;

    const slotRadial = spindleOffset - (shoeThickness + half * sin) / cos;
    const slotReach = Math.sqrt(radius ** 2 - Math.max(slotRadial, 0) ** 2);
    const opening = shoeThickness * sin / cos + kerf / cos;
    if (slotLength < 2 * slotReach + tolerance || slotLength >= shoeLength - 2 * guardThickness
        || slotWidth < opening + tolerance || slotWidth + shoeThickness * sin / cos >= shoeWidth - 2 * minShoeBearing
        || guardStartZ < shoeThickness || guardHalfWidth <= half) return;

    const swept = (minX, maxX, yNear, yFar, minZ, maxZ) => aabb(
        [minX, start + yNear, minZ], [maxX, end + yFar, maxZ],
    );
    const shoeBottom = max[2];
    const shoeTop = max[2] + shoeThickness;
    const shoeLeft = station - shoeWidth / 2;
    const shoeRight = station + shoeWidth / 2;
    const slot = station - shoeThickness * sin / (2 * cos);
    const shoe = [
        swept(shoeLeft, slot - slotWidth / 2, -shoeLength / 2, shoeLength / 2, shoeBottom, shoeTop),
        swept(slot + slotWidth / 2, shoeRight, -shoeLength / 2, shoeLength / 2, shoeBottom, shoeTop),
        swept(slot - slotWidth / 2, slot + slotWidth / 2, -shoeLength / 2, -slotLength / 2, shoeBottom, shoeTop),
        swept(slot - slotWidth / 2, slot + slotWidth / 2, slotLength / 2, shoeLength / 2, shoeBottom, shoeTop),
    ];
    const blade = swept(
        centerX - radius * sin - half * cos, centerX + radius * sin + half * cos,
        -radius, radius, centerZ - radius * cos - half * sin, centerZ + radius * cos + half * sin,
    );
    const guard = swept(
        centerX - (radius + guardThickness) * sin - guardHalfWidth,
        centerX + (radius + guardThickness) * sin + guardHalfWidth,
        -radius - guardThickness, radius + guardThickness,
        max[2] + guardStartZ, centerZ + (radius + guardThickness) * cos + guardThickness,
    );
    const motor = swept(
        centerX + motorOffset[0] - motorSize[0] / 2, centerX + motorOffset[0] + motorSize[0] / 2,
        motorOffset[1] - motorSize[1] / 2, motorOffset[1] + motorSize[1] / 2,
        centerZ + motorOffset[2] - motorSize[2] / 2, centerZ + motorOffset[2] + motorSize[2] / 2,
    );
    const calibrated = [blade, ...shoe, guard, motor];
    if (calibrated.some(box => !valid([box.min.toArray(), box.max.toArray()]))
        || motor.min.z < shoeTop + tolerance || motor.intersectsBox(guard)
        || occupied.some(bounds => !valid(bounds)
            || calibrated.some(tool => tool.intersectsBox(aabb(...bounds).expandByScalar(tolerance))))) return;

    const length = max[1] - min[1];
    return {
        removed: outlineVolume([[bottomLeft, min[2]], [bottomRight, min[2]], [topRight, max[2]], [topLeft, max[2]]], length),
        pieces: [
            outlineVolume([[min[0], min[2]], [bottomLeft, min[2]], [topLeft, max[2]], [min[0], max[2]]], length),
            outlineVolume([[bottomRight, min[2]], [max[0], min[2]], [max[0], max[2]], [topRight, max[2]]], length),
        ],
    };
}

for (const row of fixture.cases) {
    const parent = row.from ? fixture.cases.find(entry => entry.id === row.from) : row;
    const value = check({ ...parent, ...row, settings: { ...parent.settings, ...row.settings } });
    assert.equal(Boolean(value), row.accepted, row.id);
    if (value) {
        assert(Math.abs(value.removed - row.expected.removed) < 1e-8, row.id);
        for (const [index, volume] of value.pieces.entries()) assert(Math.abs(volume - row.expected.pieces[index]) < 1e-8, row.id);
    }
}
console.log(`Three.js verified ${fixture.cases.length} portable circular-saw crosscut cases`);

