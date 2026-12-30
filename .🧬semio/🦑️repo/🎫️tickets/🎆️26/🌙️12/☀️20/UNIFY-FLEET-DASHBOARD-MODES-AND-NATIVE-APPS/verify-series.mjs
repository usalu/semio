import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { group, greatest, max, mean, sum } from "d3-array";
const { end, samples, expected } = JSON.parse(readFileSync(process.argv[2]));
const window = samples.filter(row => row.at >= end - 3_600_000 && row.at <= end);
for (const metric of ["cpu", "memory", "power"]) {
    const data = [];
    for (const byNode of group(window, row => Math.floor(row.at / 60000), row => row.node).values()) {
        const points = Array.from(byNode.values(), series => greatest(series, row => row.at)).filter(row => row[metric] != null);
        if (!points.length) continue;
        data.push([max(points, row => row.at), (metric === "power" ? sum : mean)(points, row => row[metric]), points.length]);
    }
    assert.deepEqual(data, expected[metric]);
}
console.log("D3 fleet series match");
