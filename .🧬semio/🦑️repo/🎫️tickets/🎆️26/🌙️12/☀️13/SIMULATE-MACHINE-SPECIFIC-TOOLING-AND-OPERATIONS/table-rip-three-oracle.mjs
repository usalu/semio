import assert from "node:assert/strict";
import { Box3, Vector3 } from "three";

const fixture = await Bun.file(new URL("./table-rip-cut.json", import.meta.url)).json();
const box = ([low, high]) => new Box3(new Vector3(...low), new Vector3(...high));
const tolerance = 1e-9;

function measure(row) {
    const { stock, timber, certified, station, fence, feed: [start, end], tool } = row;
    const {
        radius, kerf, exposure, maximumCutHeight, fenceCapacity, maxTravel, minimumStrip,
        knifeThickness, knifeGap, knifeLength, knifeHeight, tableLength, tableWidth, guardClearance, guardThickness, fenceThickness,
        slotLength, slotWidth, slotClearance,
    } = tool;
    if (!timber || !certified || ![...stock.flat(), station, fence, start, end].every(Number.isFinite)
        || !Object.values(tool).every(value => Number.isFinite(value) && value > tolerance)) return;
    const [min, max] = stock;
    const stockSize = box(stock).getSize(new Vector3());
    if (stockSize.x <= tolerance || stockSize.y <= tolerance || stockSize.z <= tolerance
        || exposure >= radius || exposure > maximumCutHeight || exposure <= stockSize.z + tolerance
        || stockSize.y > fenceCapacity || Math.abs(fence - max[1]) > tolerance
        || knifeThickness + 2 * tolerance >= kerf || end - start > maxTravel
        || knifeHeight < stockSize.z + tolerance || knifeHeight + tolerance >= exposure
        || tableLength < stockSize.x + end - start || tableWidth < stockSize.y) return;

    const low = station - kerf / 2;
    const high = station + kerf / 2;
    const centerZ = min[2] + exposure - radius;
    const toothReachAtBed = Math.sqrt(radius ** 2 - (min[2] - centerZ) ** 2);
    const knifeFront = toothReachAtBed + knifeGap;
    const knifeBack = knifeFront + knifeLength;
    if (low - min[1] < minimumStrip || max[1] - high < minimumStrip
        || slotWidth < kerf + 2 * slotClearance || slotLength < toothReachAtBed + knifeBack + 2 * slotClearance
        || station - slotWidth / 2 <= min[1] + tolerance || station + slotWidth / 2 >= max[1] - tolerance
        || start + toothReachAtBed > min[0] - tolerance || end - knifeBack < max[0] + tolerance) return;

    const knife = box([[start - knifeBack, station - knifeThickness / 2, min[2]],
        [end - knifeFront, station + knifeThickness / 2, min[2] + knifeHeight]]);
    const guardLeft = low - guardClearance;
    const guardRight = high + guardClearance;
    const guardBottom = max[2] + guardClearance;
    const guardTop = Math.max(guardBottom, min[2] + exposure + guardClearance);
    const guardStart = start - toothReachAtBed;
    const guardEnd = end + toothReachAtBed;
    const shadows = [
        knife,
        box([[guardStart, guardLeft - guardThickness, guardBottom], [guardEnd, guardLeft, guardTop + guardThickness]]),
        box([[guardStart, guardRight, guardBottom], [guardEnd, guardRight + guardThickness, guardTop + guardThickness]]),
        box([[guardStart, guardLeft, guardTop], [guardEnd, guardRight, guardTop + guardThickness]]),
        box([[guardStart, fence, min[2]], [guardEnd, fence + fenceThickness, guardBottom]]),
    ];

    const [knifeBox, leftGuard, rightGuard, topGuard, fenceBox] = shadows;
    if ([leftGuard, rightGuard, topGuard].some(guard => guard.clone().expandByScalar(tolerance).intersectsBox(fenceBox) || guard.clone().expandByScalar(tolerance).intersectsBox(knifeBox))) return;

    for (const obstacle of row.occupied) {
        if (obstacle[0].some((value, i) => !Number.isFinite(value) || !Number.isFinite(obstacle[1][i]) || value >= obstacle[1][i])) return;
        const range = box(obstacle).expandByScalar(tolerance);
        if (box(stock).intersectsBox(range) || shadows.some(shadow => shadow.intersectsBox(range))) return;
        if (range.min.y > high || range.max.y < low) continue;
        const closest = range.clampPoint(new Vector3(
            (range.min.x + range.max.x) / 2, station, centerZ), new Vector3());
        const dx = Math.max(start - range.max.x, range.min.x - end, 0);
        const point = new Vector3(dx, 0, closest.z - centerZ);
        if (point.length() <= radius) return;
    }

    const volume = bounds => {
        const { x, y, z } = box(bounds).getSize(new Vector3());
        return x * y * z;
    };
    return {
        removed: volume([[min[0], low, min[2]], [max[0], high, max[2]]]),
        volumes: [volume([min, [max[0], low, max[2]]]), volume([[min[0], high, min[2]], max])],
    };
}

for (const row of fixture.cases) {
    const parent = row.from ? fixture.cases.find(entry => entry.id === row.from) : row;
    const outcome = measure({ ...parent, ...row, tool: { ...parent.tool, ...row.tool } });
    assert.equal(Boolean(outcome), row.accepted, row.id);
    if (!outcome) continue;
    assert(Math.abs(outcome.removed - row.expected.removed) < 1e-12, row.id);
    for (const [i, volume] of outcome.volumes.entries()) assert(Math.abs(volume - row.expected.volumes[i]) < 1e-12, row.id);
}
console.log(`Three.js verified ${fixture.cases.length} stationary table-rip cases`);

