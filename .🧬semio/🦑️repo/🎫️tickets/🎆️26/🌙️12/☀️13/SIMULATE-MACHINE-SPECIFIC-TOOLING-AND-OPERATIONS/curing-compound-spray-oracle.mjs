import assert from "node:assert/strict";
import {Box2, Box3, Plane, Ray, Vector2, Vector3} from "three";

const fixture = await Bun.file(import.meta.dir + "/curing-compound-spray.json").json();
const epsilon = 1e-8;
const vec = point => new Vector3(...point);
const box3 = (bounds, shift) => new Box3(vec(bounds[0]), vec(bounds[1])).translate(shift);
const xy = point => new Vector2(point.x, point.y);

function verify(row) {
    const shift = vec(row.shift ?? [0, 0, 0]);
    const stock = box3(fixture.stock, shift);
    const start = vec(row.start ?? fixture.start).add(shift);
    const setup = {...fixture.setup, ...row.setup};
    if (row.fresh === false) return {refusal: "Material"};
    if (row.observedReady === false) return {refusal: "Surface"};
    if (setup.delay < 600 || setup.delay > 7200) return {refusal: "Timing"};
    if (Math.abs(start.z - stock.max.z) > epsilon) return {refusal: "Datum"};

    const upper = start.clone().setZ(stock.max.z + setup.standoff);
    const surface = new Plane(new Vector3(0, 0, 1), -stock.max.z);
    const axis = new Vector3(0, 1, 0);
    const rays = [-0.5, 0.5].map(part => new Ray(upper, new Vector3(0, 0, -1).applyAxisAngle(axis, part * setup.fan)));
    const rims = rays.map(ray => ray.intersectPlane(surface, new Vector3()));
    if (Math.abs(rims[0].distanceTo(rims[1]) - setup.width) > epsilon) return {refusal: "Fan"};
    const travel = axis.multiplyScalar(setup.length);
    const landing = rims.flatMap(point => [point, point.clone().add(travel)]);
    const patch = new Box2().setFromPoints(landing.map(xy));
    const sizes = patch.getSize(new Vector2());
    const area = sizes.x * sizes.y;
    const duration = travel.length() / setup.speed;
    const liquidDraw = setup.flow * duration;
    const wetVolume = liquidDraw * setup.efficiency;
    if (Math.abs(wetVolume / area - setup.film) > 0.05 * setup.film) return {refusal: "Dose"};
    if (travel.length() > setup.traverse) return {refusal: "Travel"};
    if (!new Box2(xy(stock.min), xy(stock.max)).expandByScalar(epsilon).containsBox(patch)) return {refusal: "Coverage"};

    const nozzleHead = new Box3(
        upper.clone().subScalar(setup.nozzleRadius),
        upper.clone().addScalar(setup.nozzleRadius),
    );
    const halfBody = vec(setup.chassisSize).multiplyScalar(0.5);
    const housing = new Box3(
        upper.clone().sub(halfBody).setZ(upper.z),
        upper.clone().add(halfBody).setZ(upper.z + setup.chassisSize[2]),
    );
    const equipment = housing.union(nozzleHead);
    equipment.union(equipment.clone().translate(travel));
    const spray = new Box3().setFromPoints([...landing, upper, upper.clone().add(travel)]);
    if ((row.occupied ?? []).some(bounds => {
        const obstacle = box3(bounds, shift);
        return obstacle.intersectsBox(equipment) || obstacle.intersectsBox(spray);
    })) return {refusal: "Obstruction"};
    if ((row.covered ?? []).some(bounds => {
        const moved = new Box2(...bounds.map(point => new Vector2(...point).add(xy(shift))));
        const intersection = moved.intersect(patch);
        const size = intersection.getSize(new Vector2());
        return !intersection.isEmpty() && size.x > epsilon && size.y > epsilon;
    })) return {refusal: "Overlap"};
    return {refusal: "Ok", area, duration, wetVolume, liquidDraw};
}

const results = new Map(fixture.cases.map(row => [row.id, verify(row)]));
for (const row of fixture.cases) {
    const outcome = results.get(row.id);
    assert.equal(outcome.refusal, row.expect, row.id);
    if (row.expect !== "Ok") continue;
    for (const [field, expected] of Object.entries(fixture.expected)) {
        assert(Math.abs(outcome[field] - expected) < epsilon, row.id + " " + field);
    }
}
console.log("Curing compound spray passed " + fixture.cases.length + " independent Three.js cases.");
