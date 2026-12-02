import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const interpreter = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter");
const { findSceneLaneResources, SceneLaneResourceReader } = await import(pathToFileURL(resolve(interpreter, "🚚️surface-scene-lanes/📥️resources/🟦️.ts")).href);
const fixture = await Bun.file(resolve(interpreter, "🧪️tests/🚚️surface-scene-lanes/🔣️resources.json")).json();
const { window, surface, bodyKey, ref, segments, firstPage } = fixture;
const record = { key: surface, children: [1] };
const lane = { lane: ref.lane, bodyKey, field: "meshesJson", optional: false };
const nodes = new Map<number, object>([[1, { key: bodyKey, children: [2, 3] }]]);
for (const [index, segment] of segments.entries()) {
  nodes.set(index + 2, { key: `framework.resource.v1.${segment.owner}.${segment.digest}.${segment.bytes}.1`, component: { type: "container" } });
}
assert.equal(findSceneLaneResources(record, { nodes }, [ref], [lane], "other-window").length, 0);
const [plan] = findSceneLaneResources(record, { nodes }, [ref], [lane], window);
assert.ok(plan);
const receive = new SceneLaneResourceReader(plan);
const prefix = firstPage.scalar.repeat(firstPage.repeat);
assert.equal(receive.accept(plan.segments[1].page, segments[1].pages[0]), false);
assert.equal(receive.accept(plan.segments[0].page, prefix), true);
assert.equal(receive.text, undefined);
assert.equal(receive.request?.index, 2);
assert.equal(receive.accept(receive.request, "è"), false);
assert.equal(receive.accept(receive.request, segments[0].pages[1]), true);
assert.equal(receive.text, undefined);
assert.equal(receive.request?.resource.key, plan.segments[1].page.resource.key);
assert.equal(receive.accept(receive.request, segments[1].pages[0]), true);
assert.equal(receive.text, prefix + "ä🧱x");
assert.equal(Buffer.byteLength(receive.text, "utf8"), ref.bytes);
assert.equal(receive.request, undefined);
console.log("Scene resource receiver accepted all authenticated pages and rejected foreign, reordered, and corrupted data");
