/** 🧪️ The job events a drive states match the language-agnostic fixture the Rust ledger replays, and every one satisfies the schema. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import fixture from "../🧫️fixtures/🔣️.json";
import { driveSpawnedJob } from "../../🟦️.ts";
import { encodeSpawnedJobEventV1, subscribeSpawnedJobEventsV1, type SpawnedJobEventV1 } from "../🟦️.ts";
import { actorJobs } from "../../🪫️stock-deferral/🟦️.ts";

test("every fixture event satisfies the schema and its wire bytes decode back to it", () => {
  const validate = new Ajv().compile(schema);
  for (const event of fixture.events) {
    expect(validate(event)).toBe(true);
    expect(JSON.parse(new TextDecoder().decode(encodeSpawnedJobEventV1(event as SpawnedJobEventV1)))).toEqual(event);
  }
});

test("a drive that waits for memory renewal states started, waiting, resumed, stepped and finished in order", async () => {
  const heard: SpawnedJobEventV1[] = [];
  const unsubscribe = subscribeSpawnedJobEventsV1((event) => heard.push(event));
  actorJobs.begin("a", "a#1");
  let starts = 0;
  const done = driveSpawnedJob({
    job: 7n, kind: "fem.solve", input: new Uint8Array(), actorId: "a", pluginId: "s.fem3d", instanceId: 3,
    port: {
      startJob: async () => { if (starts++ === 0) throw new Error("plugin.original-stock-deferred: a running job holds the exhausted stock"); },
      stepJob: async () => ({ status: "done", value: new Uint8Array() }),
    },
  });
  await new Promise((resolve) => setTimeout(resolve, 10));
  actorJobs.end("a", "a#1");
  await done;
  unsubscribe();
  expect(heard.map((event) => event.event)).toEqual(["started", "waiting", "resumed", "stepped", "finished"]);
});
