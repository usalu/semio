import { strict as assert } from "node:assert";
import Ajv2020 from "ajv/dist/2020";

const load = async (name: string) => (await Bun.file(new URL(name, import.meta.url)).json());
const fixture = await load("./native-action-resident-trace.fixture.json");
const schema = await load("./native-action-resident-trace.schema.json");
const ajv = new Ajv2020({ allErrors: true, $data: true });
const validate = ajv.compile(schema);
assert.ok(validate(fixture), ajv.errorsText(validate.errors));
const malformed = structuredClone(fixture);
delete malformed.steps[0].identity.frame;
assert.equal(validate(malformed), false);
const extra = structuredClone(fixture);
extra.steps[0].identity.unknown = "ignored";
assert.equal(validate(extra), false);
const keys = Object.keys(fixture.identity);
const compare = ajv.compile({ type: "object", required: ["pinned", "candidate"], properties: { candidate: { type: "object", required: keys, properties: Object.fromEntries(keys.map(key => [key, { const: { $data: `/pinned/${key}` } }])) } } });
let phase = "idle";
for (const [index, step] of fixture.steps.entries()) {
 const same = keys.every(key => fixture.identity[key] === step.identity[key]);
 assert.equal(compare({ pinned: fixture.identity, candidate: step.identity }), same, `third-party identity comparison ${index}`);
 let accepted = false;
 if (step.event === "pending") accepted = phase === "idle" && step.mode === "receive" && same;
 else if (step.event === "cancel") accepted = phase === "pending" && step.mode === "none" && same;
 else if (step.event === "close") accepted = phase === "settled" && step.mode === "none" && same;
 else accepted = phase === "pending" && step.mode === "recover" && same;
 if (accepted && step.event === "pending") phase = "pending";
 if (accepted && step.event === "recover-complete") phase = "settled";
 if (accepted && step.event === "close") phase = "closed";
 assert.equal(accepted, step.accepted, `acceptance ${index}`);
 assert.equal(phase, step.phase, `phase ${index}`);
}
const owner = await Bun.file("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/🦀️.rs").text();
const producer = await Bun.file("🧰️framework/🔨️modules/🌱️value/🎟️control/📨️reply/🏭️producer-engine/🦀️.rs").text();
for (const text of ["if self.action.pending(){return fail", "if recover&&selected==identity&&was_original==is_original", "None if recover=>return Err", "if self.close_reply.is_none(){return Ok(reply.pending())}"]) assert.ok(owner.includes(text), text);
for (const text of ["self.active!=Some(action.invocation.action)", "action.invocation.source!=source", "action.invocation.work!=work", "if fresh{self.producer.receive", "else{self.producer.recover"]) assert.ok(producer.includes(text), text);
console.log(`PASS ${fixture.steps.length} detached trace steps, Ajv schema and identity oracle, current source boundary`);
