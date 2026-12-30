import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";

const fixture = JSON.parse(await readFile(new URL("./door-partition.fixture.json", import.meta.url), "utf8"));
const rectangleArea = ({ min, max }) => (max[0] - min[0]) * (max[1] - min[1]);
const gross = rectangleArea(fixture.host);
const areas = fixture.openings.map(({ id, bounds }) => [id, rectangleArea(bounds)]);
const net = gross - areas.reduce((sum, [, area]) => sum + area, 0);
const flux = area => area * fixture.expected.delta_k / fixture.expected.resistance_m2k_w;
assert.deepEqual([gross, net, areas], [fixture.expected.gross_area, fixture.expected.net_area, fixture.expected.opening_areas]);
assert.equal(flux(gross), fixture.expected.plain_flux_w);
assert.equal(flux(net) + areas.reduce((sum, [, area]) => sum + flux(area), 0), fixture.expected.split_flux_w);
