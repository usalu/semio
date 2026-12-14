import assert from "node:assert/strict";
import { orient2d } from "robust-predicates";
import { Line3, Plane, Vector3 } from "three";

const examples = await Bun.file(new URL("./ifc-hole-bridge-cases.json", import.meta.url)).json();
const side = ([ax, ay], [bx, by], [cx, cy]) => -orient2d(ax, ay, bx, by, cx, cy);
const vector = ([x, y]) => new Vector3(x, y, 0);

for (const { id, outer, hole, rightmost, intersectionX, rayNode, refinedNode } of examples) {
    const actualRightmost = hole.findIndex(([x]) => x === Math.max(...hole.map(point => point[0])));
    assert.equal(actualRightmost, rightmost, id);
    const origin = hole[actualRightmost];
    const section = new Plane(new Vector3(0, 1, 0), -origin[1]);
    const hits = outer.flatMap((a, i) => {
        const next = (i + 1) % outer.length;
        const b = outer[next];
        if (a[1] === b[1]) return [];
        const point = section.intersectLine(new Line3(vector(a), vector(b)), new Vector3());
        return point && point.x >= origin[0] ? [[point.x, a[0] > b[0] ? i : next]] : [];
    }).sort(([a], [b]) => a - b);
    assert.deepEqual(hits[0] ?? [null, null], [intersectionX, rayNode], id);
    if (!hits.length) {
        assert.equal(refinedNode, null, id);
        continue;
    }
    const [x, endpoint] = hits[0];
    const intersection = [x, origin[1]];
    const target = outer[endpoint];
    if (target[0] === x && target[1] === origin[1]) {
        assert.equal(refinedNode, endpoint, id);
        continue;
    }
    const triangle = target[1] < origin[1] ? [origin, target, intersection] : [origin, intersection, target];
    const eligible = outer.flatMap((point, index) => {
        const prev = outer[(index + outer.length - 1) % outer.length];
        const next = outer[(index + 1) % outer.length];
        const inside = triangle.every((a, i) => side(a, triangle[(i + 1) % 3], point) >= 0);
        if (index === endpoint || point[0] < origin[0] || !inside || side(prev, point, next) >= 0) return [];
        return [[index, Math.atan2(Math.abs(point[1] - origin[1]), point[0] - origin[0])]];
    }).sort((a, b) => a[1] - b[1]);
    assert.equal(eligible[0]?.[0] ?? endpoint, refinedNode, id);
}
console.log(JSON.stringify({ cases: examples.map(example => example.id), oracle: ["three", "robust-predicates"] }));
