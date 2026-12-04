// 📄 Cross-check generated document inputs and expected cut volume.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { evaluate } from "mathjs";

const cases = JSON.parse(readFileSync(new URL("./process-actions-machines-import.json", import.meta.url)));
const file = fmt => new URL(cases.find(s => s.name.startsWith(`I-${fmt} valid `) && s.files).files.paths[0], import.meta.url);
const fixture = JSON.parse(readFileSync(file("json")));
const stock = fixture.stockPayload.solid;
const step = fixture.stepPayloads[0];
const tool = step.measure.tool;
assert.equal(step.measure.measure, "cut");
assert.equal(step.enabled, true);
assert.deepEqual(step.measure.pose.position, [0, 0, 0]);
assert.deepEqual(fixture.stockPayload.pose.position, [0, 0, 0]);
assert.ok(["width", "depth", "height"].every(k => tool[k] < stock[k]));
assert.equal(evaluate("sw * sd * sh - tw * td * th", {sw: stock.width, sd: stock.depth, sh: stock.height, tw: tool.width, td: tool.depth, th: tool.height}), 0.9997);
const hub = JSON.parse(readFileSync(new URL("../../../../../../../🌎️hub/🧩️compositions/🏭️process/🧩️component/🔣️.json", import.meta.url)));
assert.equal(readFileSync(file("txt"), "utf8"), hub.manifest.examples[0].artifactJson);
