/** 🧪️ An instance is reopened under the hub actor transactionally, checked against the same lifecycle as an XState machine. */
import Ajv from "ajv";
import { describe, expect, test } from "bun:test";
import { createActor, setup } from "xstate";

import { createInstanceUnderActorV1, hubActorConnectingTextV1, hubActorOfInstanceV1, reopenUnderHubActorV1 } from "./module.ts";
import fixture from "./fixture.json";
import schema from "./fixture.schema.json";

type Case = (typeof fixture.cases)[number];

function handleFor(events: string[], ids: number[]) {
  return { createApp: async (_appId: string, actor?: string) => { events.push(`create:${actor}`); return ids.shift()!; } };
}

async function run(row: Case) {
  const events: string[] = [], answers = [...row.current];
  const handle = handleFor(events, row.openedUnder === null ? [fixture.successor] : [fixture.predecessor, fixture.successor]);
  if (row.openedUnder !== null) await createInstanceUnderActorV1(handle, fixture.appId, row.openedUnder);
  events.length = 0;
  const reopening = await reopenUnderHubActorV1({
    handle,
    appId: fixture.appId,
    instanceId: fixture.predecessor,
    current: () => answers.shift()!,
    adopt: (instanceId) => events.push(`adopt:${instanceId}`),
    publish: async () => { events.push("publish"); if (row.publishFails) throw new Error("publish"); },
    destroy: async (instanceId) => { events.push(`destroy:${instanceId}`); },
  }, fixture.actor);
  for (const verb of row.settle) await reopening![verb as "commit" | "rollback"]().catch((error: Error) => expect(error.message).toBe("publish"));
  return { reopened: reopening !== null, events, handle };
}

function model(row: Case) {
  const events: string[] = [];
  const emit = (...names: string[]) => () => { events.push(...names); };
  const machine = setup({ types: { events: {} as { type: "commit" | "rollback" } } }).createMachine({
    initial: "deciding",
    states: {
      deciding: { always: [{ guard: () => row.openedUnder === fixture.actor || !row.current[0], target: "kept" }, { target: "creating" }] },
      creating: { entry: emit(`create:${fixture.actor}`), always: [{ guard: () => !row.current[1], target: "kept", actions: emit(`destroy:${fixture.successor}`) }, { target: "adopted" }] },
      adopted: {
        entry: emit(`adopt:${fixture.successor}`),
        on: {
          commit: { target: "committed", actions: emit("publish", `destroy:${fixture.predecessor}`) },
          rollback: { target: "rolledBack", actions: emit(`adopt:${fixture.predecessor}`, `destroy:${fixture.successor}`) },
        },
      },
      committed: { type: "final" },
      rolledBack: { type: "final" },
      kept: { type: "final" },
    },
  });
  const actor = createActor(machine).start();
  const reopened = actor.getSnapshot().value === "adopted";
  for (const verb of row.settle) actor.send({ type: verb as "commit" | "rollback" });
  return { reopened, events };
}

describe("hub actor", () => {
  test("the fixture matches its schema", () => {
    const validate = new Ajv({ allowUnionTypes: true }).compile(schema);
    expect(validate(fixture) ? [] : validate.errors).toEqual([]);
  });

  test.each(fixture.labels)("notice in $locale", ({ locale, text }) => {
    expect(hubActorConnectingTextV1(locale)).toBe(text);
  });

  test.each(fixture.cases)("$name", async (row) => {
    const actual = await run(row);
    expect({ reopened: actual.reopened, events: actual.events }).toEqual({ reopened: row.reopened, events: row.events });
    expect(model(row)).toEqual({ reopened: row.reopened, events: row.events });
  });

  test("records only instances opened under an actor, per handle, until they are destroyed", async () => {
    const handle = handleFor([], [fixture.predecessor, fixture.successor]);
    await createInstanceUnderActorV1(handle, fixture.appId, undefined);
    expect(hubActorOfInstanceV1(handle, fixture.predecessor)).toBeUndefined();
    await createInstanceUnderActorV1(handle, fixture.appId, fixture.actor);
    expect(hubActorOfInstanceV1(handle, fixture.successor)).toBe(fixture.actor);
    expect(hubActorOfInstanceV1({}, fixture.successor)).toBeUndefined();
    const committed = await run(fixture.cases[2]!);
    expect(hubActorOfInstanceV1(committed.handle, fixture.predecessor)).toBeUndefined();
    expect(hubActorOfInstanceV1(committed.handle, fixture.successor)).toBe(fixture.actor);
  });

  test("a detach issued right after rollback still addresses the successor", async () => {
    let adopted = fixture.predecessor;
    const reopening = await reopenUnderHubActorV1({
      handle: handleFor([], [fixture.successor]),
      appId: fixture.appId,
      instanceId: fixture.predecessor,
      current: () => true,
      adopt: (instanceId) => { adopted = instanceId; },
      publish: async () => {},
      destroy: async () => {},
    }, fixture.actor);
    const settled = reopening!.rollback();
    expect(adopted).toBe(fixture.successor);
    await settled;
    expect(adopted).toBe(fixture.predecessor);
  });
});
