/** 🪟️ Exercises Text response routing across repaint, cancellation and closed previews. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { createActor, createMachine } from "xstate";
import transport from "../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🔐️scene-read/📝️text/🧬️schema/📡️transport.json" with { type: "json" };
import actorFixture from "../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🔐️scene-read/📝️text/🧪️tests/📡️transport.json" with { type: "json" };
import fixture from "./🔣️reply.json" with { type: "json" };

const validate = new Ajv2020({ strict: true }).compile(transport);
const { kind: _requestKind, ...authority } = fixture.request;

for (const row of fixture.cases) test(row.id, () => {
  expect(validate(fixture.request)).toBe(true);
  const event = { ...(row.event === "cancelled" ? actorFixture.cancelled : actorFixture.reply), ...authority, ...row.changes };
  expect(validate(event)).toBe(true);
  const matches = () => Object.entries(authority).every(([key, value]) => event[key as keyof typeof authority] === value);
  const lifecycle = createMachine({
    initial: row.state,
    states: {
      pending: { on: { result: { guard: matches, target: "published" } } },
      cancelling: { on: { cancelled: { guard: matches, target: "retired" } } },
      retired: {},
      published: {},
    },
  });
  const actor = createActor(lifecycle).start();
  actor.send({ type: row.event });
  expect(actor.getSnapshot().value).toBe(row.expected);
  actor.stop();
});
