const fs = require("node:fs");
const path = require("node:path");
const clipping = require("polygon-clipping");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "concave.json"), "utf8"));
const polygon = (name) => [fixture.rings[name]];
const area = (multi) => multi.reduce((sum, poly) => sum + poly.reduce((total, ring, index) => {
    const signed = ring.reduce((value, p, i) => {
        const q = ring[(i + 1) % ring.length];
        return value + p[0] * q[1] - q[0] * p[1];
    }, 0) / 2;
    return total + (index ? -1 : 1) * Math.abs(signed);
}, 0), 0);
for (const test of fixture.cases) {
    const shadow = area(clipping.intersection(polygon(test.receiver), clipping.union(...test.casters.map(polygon))));
    if (Math.abs(shadow - test.shadow) > 1e-9) throw new Error(JSON.stringify({test, shadow}));
}
console.log(`${fixture.cases.length} independent polygon-clipping cases passed`);
