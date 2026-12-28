import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createActor, createMachine } from "xstate";
import Ajv from "ajv";
import isEqualWith from "lodash/isEqualWith.js";

const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/📥️snapshot-import/🧬️geometry/🛬️owner/🧪️tests/🔣️.json", "utf8"));
const receiver = createMachine({
  initial: "decode",
  states: {
    decode: { on: { decoded: "ready" } },
    ready: { on: { start: "taking" } },
    taking: { on: { advance: "taking", complete: "delivered", cancel: "closed" } },
    delivered: { type: "final" },
    closed: { type: "final" },
  },
});

const observations = {
  decode: [false, false, false, false, "decode"],
  ready: [true, false, false, false, "handoff"],
  taking: [false, true, false, false, "handoff"],
  delivered: [false, false, true, false, "refuse"],
  closed: [false, true, false, true, "refuse"],
};
const sequences = {
  decode: [],
  start: ["decoded"],
  continue: ["decoded", "start", "advance", "advance"],
  delivered: ["decoded", "start", "advance", "complete"],
  cancel: ["decoded", "start", "advance", "cancel"],
};

for (const { id, ready, handoffPending, output, closing, route } of fixture.receiverTurns) {
  const actor = createActor(receiver).start();
  for (const type of sequences[id]) actor.send({ type });
  assert.deepEqual(observations[actor.getSnapshot().value], [ready, handoffPending, output, closing, route], id);
  actor.stop();
}
console.log(`${fixture.receiverTurns.length} receiver turns matched the independent XState lifecycle`);

const envelopes = JSON.parse(readFileSync("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/📥️snapshot-import/🧬️geometry/📨️media/🧪️tests/🔣️.json", "utf8"));
const media = new Ajv({ strict: true }).compile({
  type: "object",
  properties: {
    port: { const: "kit:in" },
    class: { const: "kit" },
    form: { const: "type" },
    schema: { const: "block5d.catalog.geometry.v2" },
    kind: { const: "structured" },
    extent: { type: "integer", minimum: 1, maximum: 16384 },
  },
  required: ["port", "class", "form", "schema", "kind", "extent"],
});
for (const row of envelopes) {
  const extent = new TextEncoder().encode(row.json.repeat(row.repeat ?? 1)).byteLength;
  assert.equal(media({ ...row, extent }), row.accepted, row.id);
}
console.log(`${envelopes.length} media envelopes matched the Ajv and UTF-8 byte reference`);

const mergeCases = JSON.parse(readFileSync("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/📥️snapshot-import/🧬️geometry/🧩️merge/🧪️tests/🔣️.json", "utf8"));
const equivalent = (left, right) => isEqualWith(left, right, (a, b) => typeof a === "number" && typeof b === "number" ? Object.is(a, b) : undefined);
function referenceMerge(base, incoming, cancelled) {
  const additions = {};
  for (const [table, rows] of Object.entries(incoming)) {
    const known = Map.groupBy(base[table], row => row.id);
    additions[table] = [];
    for (const row of rows) {
      const collisions = known.get(row.id) ?? [];
      if (collisions.length > 1 || collisions.some(old => !equivalent(old, row))) return "conflict";
      if (!collisions.length) additions[table].push(row);
    }
  }
  if (cancelled) return "cancel";
  if (!Object.values(additions).some(rows => rows.length)) return "unchanged";
  return "changed";
}
for (const law of mergeCases) {
  const incoming = { parts: [{ id: "block", width: -0 }], grips: [{ id: "socket", name: "Socket" }] };
  const base = structuredClone(incoming);
  if (law.base === "unrelated") { base.parts[0].id = "previous"; base.grips[0].id = "prior"; }
  if (law.base === "sameGrip") base.parts = [];
  if (law.base === "duplicate") base.parts.push(structuredClone(base.parts[0]));
  if (law.edit === "signedZero") base.parts[0].width = 0;
  if (law.edit === "gripLabel") base.grips[0].name = "Different";
  assert.equal(referenceMerge(base, incoming, law.id === "cancel"), law.outcome, law.id);
}
console.log(`${mergeCases.length} catalog merges matched the Lodash and IEEE-754 reference`);

const source = createMachine({
  initial: "captured",
  states: {
    captured: { on: { deny: "captured", admit: "admitting" } },
    admitting: { on: { settle: "alias", cancel: "return" } },
    alias: { on: { receive: "decoder", cancel: "return" } },
    decoder: {},
    return: { on: { denyReturn: "return", fundReturn: "returned" } },
    returned: { type: "final" },
  },
});
const custody = createActor(source).start();
for (const state of fixture.sourceTurns) {
  custody.send({ type: state.event });
  const phase = custody.getSnapshot().value;
  assert.equal(phase, state.phase, state.id);
  assert.equal(phase === "alias" || phase === "decoder", state.hasAlias, state.id);
}
custody.stop();
console.log(`${fixture.sourceTurns.length} source-admission turns matched the independent XState lifecycle`);

const retirementCases = JSON.parse(readFileSync("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/📥️snapshot-import/🧬️geometry/🛬️owner/♻️close/🧪️tests/🔣️.json", "utf8"));
const retirement = createMachine({
  initial: "Select",
  context: ({ input }) => input,
  states: {
    Select: {
      always: [
        { guard: ({ context }) => context.receiver?.pending, target: "Recover" },
        { guard: ({ context }) => context.receiver && !context.receiver.empty, target: "Decoder" },
        { guard: ({ context }) => context.receiver?.empty, target: "DecoderShell" },
        { guard: ({ context }) => context.wire === false, target: "Wire" },
        { guard: ({ context }) => context.wire === true, target: "WireShell" },
        { guard: ({ context }) => context.alias, target: "Alias" },
        { target: "Done" },
      ],
    },
    Recover: {}, Decoder: {}, DecoderShell: {}, Wire: {}, WireShell: {}, Alias: {}, Done: {},
  },
});
for (const law of retirementCases) {
  const custody = createActor(retirement, { input: law }).start();
  assert.equal(custody.getSnapshot().value, law.next, law.id);
  custody.stop();
}
console.log(`${retirementCases.length} decoder-retirement frontiers matched the independent XState lifecycle`);
