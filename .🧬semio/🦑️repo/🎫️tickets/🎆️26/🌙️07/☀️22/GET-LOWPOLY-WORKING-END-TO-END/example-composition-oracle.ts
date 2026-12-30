/** 🛍️ Cross-checks authored Lowpoly example compositions with AJV and Three.js. */
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { resolve } from "node:path";
import Ajv2020 from "ajv/dist/2020";
import { Euler, Quaternion, Vector3 } from "three";

const examples = resolve("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples");
const gallery = examples + "/🧱️gallery";
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const validate = new Ajv2020({ allErrors: true, strict: false }).compile(read(gallery + "/🧬️schema/🔣️.json"));
const contract = read(gallery + "/🧪️tests/🔬️unit/🧫️composition.json");
const catalogue = readFileSync(gallery + "/🦀️.rs", "utf8");
const scenes = new Map<string, any>();
for (const name of readdirSync(examples)) {
    if (!/^(🌳️|🏠️|🚗️|🤖️|📦️|🌲️forest-pavilion|🏘️)/u.test(name)) continue;
    const directory = examples + "/" + name;
    const { id, label, icon } = await import(directory + "/🟦️.ts");
    const metadata = [id, label.en, label.de, icon].map(value => JSON.stringify(value)).join(", ");
    assert(catalogue.includes(`(${metadata},`), `catalogue metadata disagrees for ${id}`);
    const scene = read(directory + "/🖼️assets/🎬️scene.json");
    assert(validate(scene), JSON.stringify(validate.errors));
    scenes.set(id, scene);
}
const native = "hexagonal-cut-concrete-forest-left";
const expand = (scene: any, trail: string[] = []): number => {
    return (scene.objects?.length ?? 0) + (scene.components ?? []).reduce((total: number, entry: any) => {
        assert(!trail.includes(entry.example));
        if (entry.example === native) return total + 1;
        const reused = scenes.get(entry.example);
        assert(reused, entry.example);
        return total + expand(reused, [...trail, entry.example]);
    }, 0);
};
assert.equal(expand(scenes.get("forest-pavilion")), 38);
assert.equal(expand(scenes.get("market-square")), 43);
assert.equal(expand(contract.nested), contract.nestedCount);
const reused = new Set([...scenes.values()].flatMap(scene => (scene.components ?? []).map((entry: any) => entry.example)));
for (const id of ["tree", "house", "car", "character", "crate", native]) assert(reused.has(id), id);
const observed: number[][] = [];
for (const component of contract.placed.components) {
    for (const object of scenes.get(component.example).objects) {
        const rotation = new Quaternion().setFromEuler(new Euler(0, (component.rotation ?? 0) * Math.PI / 180, 0, "XYZ"));
        observed.push(new Vector3(...object.position).multiplyScalar(component.scale).applyQuaternion(rotation).add(new Vector3(...component.position)).toArray());
    }
}
assert.equal(observed.length, contract.positions.length);
for (const [index, position] of observed.entries()) for (const [axis, coordinate] of position.entries()) {
    assert(Math.abs(coordinate - contract.positions[index][axis]) < 1e-10);
}
for (const invalid of contract.invalid.slice(1)) assert(!validate(invalid), JSON.stringify(invalid));
console.log("7 scene schemas, 6 reused assets, 2 composed scenes, 4 independent placed positions");
