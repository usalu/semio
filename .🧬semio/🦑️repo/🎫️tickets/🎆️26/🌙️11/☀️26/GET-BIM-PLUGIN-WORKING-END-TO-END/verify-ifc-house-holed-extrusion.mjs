import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { ExtrudeGeometry, Path, Shape, Vector3 } from "three";

const fixture = await Bun.file(new URL("./ifc-house-holed-extrusion-cases.json", import.meta.url)).json();
const source = await Bun.file(fixture.source).text();
assert.equal(createHash("sha256").update(source).digest("hex"), fixture.sha256);
const model = JSON.parse(source);

function draw(path, ring) {
    path.moveTo(ring[0].point.x, ring[0].point.y);
    for (const [index, {point: start, bulge}] of ring.entries()) {
        const finish = ring[(index + 1) % ring.length].point;
        if (!bulge) {
            path.lineTo(finish.x, finish.y);
            continue;
        }
        const dx = finish.x - start.x, dy = finish.y - start.y;
        const chord = Math.hypot(dx, dy), theta = 4 * Math.atan(bulge);
        const centerOffset = (1 - bulge * bulge) / (4 * bulge);
        const cx = (start.x + finish.x) / 2 - dy * centerOffset;
        const cy = (start.y + finish.y) / 2 + dx * centerOffset;
        const radius = chord * (1 + bulge * bulge) / (4 * Math.abs(bulge));
        const first = Math.atan2(start.y - cy, start.x - cx);
        path.absarc(cx, cy, radius, first, first + theta, bulge < 0);
    }
    return path;
}

function volume(position) {
    const a = new Vector3(), b = new Vector3(), c = new Vector3();
    let sum = 0;
    for (let i = 0; i < position.count; i += 3) {
        a.fromBufferAttribute(position, i);
        b.fromBufferAttribute(position, i + 1);
        c.fromBufferAttribute(position, i + 2);
        sum += a.dot(b.cross(c)) / 6;
    }
    return Math.abs(sum);
}

function assertClosedRingMesh(position, expectedEuler, label) {
    const points = new Set(), edges = new Map();
    for (let i = 0; i < position.count; i += 3) {
        const triangle = [i, i + 1, i + 2].map(j =>
            [position.getX(j), position.getY(j), position.getZ(j)].join(","));
        assert.equal(new Set(triangle).size, 3, label + " degenerate triangle");
        for (const [j, start] of triangle.entries()) {
            points.add(start);
            const end = triangle[(j + 1) % 3];
            const direction = start < end ? 1 : -1;
            const key = direction > 0 ? start + ">" + end : end + ">" + start;
            const previous = edges.get(key) ?? [0, 0];
            edges.set(key, [previous[0] + 1, previous[1] + direction]);
        }
    }
    for (const [uses, balance] of edges.values()) {
        assert.equal(uses, 2, label + " edge incidence");
        assert.equal(balance, 0, label + " face winding");
    }
    assert.equal(points.size - edges.size + position.count / 3, expectedEuler, label + " Euler characteristic");
}

function checkBounds(actual, expected, label) {
    actual.forEach((value, i) => assert.ok(Math.abs(value - expected[i]) <= fixture.maximumBoundsError, label));
}

const results = fixture.slabs.map(expected => {
    const slab = model.slabs[expected.id], storey = model.storeys[slab.storey];
    const elevation = Object.values(model.storeys)
        .filter(row => row.building === storey.building && row.level >= 0 && row.level < storey.level)
        .reduce((sum, row) => sum + row.height, slab.offset);
    const layers = model.slab_types[slab.slab_type].layers.map(layer => layer.thickness);
    assert.deepEqual(layers, expected.layerThicknesses, expected.id);
    const shape = draw(new Shape(), slab.boundary);
    shape.holes = slab.holes.map(ring => draw(new Path(), ring));
    let top = elevation;
    const measured = layers.map(thickness => {
        const bottom = top - thickness;
        const geometry = new ExtrudeGeometry(shape, {depth: thickness, steps: 1, bevelEnabled: false, curveSegments: fixture.curveSegments});
        geometry.translate(0, 0, bottom);
        geometry.computeBoundingBox();
        const {min, max} = geometry.boundingBox;
        checkBounds(min.toArray(), [expected.minimum[0], expected.minimum[1], bottom], expected.id + " lower layer bounds");
        checkBounds(max.toArray(), [expected.maximum[0], expected.maximum[1], top], expected.id + " upper layer bounds");
        const position = geometry.getAttribute("position");
        const triangles = position.count / 3;
        assert.equal(triangles, fixture.trianglesPerLayer, expected.id);
        assertClosedRingMesh(position, fixture.eulerCharacteristic, expected.id);
        const measuredVolume = volume(position);
        assert.ok(Math.abs(measuredVolume - expected.netArea * thickness) <= fixture.maximumVolumeError, expected.id + " layer volume");
        geometry.dispose();
        top = bottom;
        return {triangles, measuredVolume};
    });
    assert.ok(Math.abs(top - expected.minimum[2]) <= fixture.maximumBoundsError, expected.id + " lower slab bound");
    assert.ok(Math.abs(elevation - expected.maximum[2]) <= fixture.maximumBoundsError, expected.id + " upper slab bound");
    return {id: expected.id, layers: measured};
});
console.log(JSON.stringify({oracle: "three", results}));
