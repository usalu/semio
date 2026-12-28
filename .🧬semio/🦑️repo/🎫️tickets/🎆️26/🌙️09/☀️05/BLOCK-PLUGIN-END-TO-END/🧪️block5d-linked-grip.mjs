import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { vec2 } from "gl-matrix";
import fixture from "./🔣️block5d-linked-grip.json" with { type: "json" };

const source = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🌲️hexagonal-cut-concrete-forest-left/🖼️assets/🌲️hexagonal-cut-concrete-forest/🗣️.dsl.semio";
const dsl = await readFile(source, "utf8");
assert.ok(dsl.includes(`id="${fixture.partId}"`));
assert.ok(dsl.includes(`x=${fixture.camera.x} y=${fixture.camera.y} zoom=${fixture.camera.zoom}`));
const grip = fixture.grip;
assert.ok(dsl.includes(`${grip.id} ${grip.kind} ${grip.angle}rad ${grip.radius2d} @${grip.position.join(",")} ^${grip.direction.join(",")} ${grip.radius3d}`));
const center = vec2.rotate(vec2.create(), [grip.radius2d, 0], [0, 0], grip.angle);
assert.ok(vec2.distance(center, [grip.radius2d * Math.cos(grip.angle), grip.radius2d * Math.sin(grip.angle)]) < 1e-6);
const transformed = await readFile(new URL("./🧪️pages-linked-grip.ts", import.meta.url), "utf8");
assert.ok(new Bun.Transpiler({ loader: "ts" }).transformSync(transformed).length > 0);
console.log(JSON.stringify({ planCenter: Array.from(center), worldCenter: grip.position, target: `grip:${grip.id}` }));
