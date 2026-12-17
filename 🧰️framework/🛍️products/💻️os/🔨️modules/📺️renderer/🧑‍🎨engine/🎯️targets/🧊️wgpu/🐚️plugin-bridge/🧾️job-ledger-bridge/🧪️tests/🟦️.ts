/** 🧪️ A drive's job facts reach the renderer's job-event door as the bytes the Rust ledger decodes, and a Cancel press reaches the drive. */
import { expect, test } from "bun:test";
import { driveSpawnedJob } from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🧵️spawned-job/🟦️.ts";
import { actorJobs } from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🧵️spawned-job/🪫️stock-deferral/🟦️.ts";
import { registerIsolatedJobCancellation } from "../../🎛️contributions-and-effects/🟦️.ts";
import { installSpawnedJobLedgerBridge, type SpawnedJobCancelDoor } from "../🟦️.ts";

test("a job waiting for memory renewal reaches the Rust door as started, waiting, resumed, stepped and finished", async () => {
  const door: SpawnedJobCancelDoor = {};
  const heard: Record<string, unknown>[] = [];
  const uninstall = installSpawnedJobLedgerBridge((bytes) => { heard.push(JSON.parse(new TextDecoder().decode(bytes))); return true; }, door);
  actorJobs.begin("a", "a#1");
  let starts = 0;
  const done = driveSpawnedJob({ job: 7n, kind: "fem.modal", input: new Uint8Array(), actorId: "a", port: {
    startJob: async () => { if (starts++ === 0) throw new Error("plugin.original-stock-deferred: a running job holds the exhausted stock"); },
    stepJob: async () => ({ status: "done", value: new Uint8Array() }),
  } });
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(heard.map((event) => event.event)).toEqual(["started", "waiting"]);
  actorJobs.end("a", "a#1");
  await done;
  expect(heard.map((event) => event.event)).toEqual(["started", "waiting", "resumed", "stepped", "finished"]);
  expect(heard[0]).toMatchObject({ key: "a#7", actorId: "a", job: "7", kind: "fem.modal" });
  uninstall();
  expect(door.semioCancelSpawnedJob).toBeUndefined();
});

test("a Cancel press the Rust ledger raises for a row stops the drive that owns the job, once it is registered", () => {
  const door: SpawnedJobCancelDoor = {};
  const uninstall = installSpawnedJobLedgerBridge(() => true, door);
  let cancelled = 0;
  const unregister = registerIsolatedJobCancellation(1, 9n, () => { cancelled += 1; }, "b#9");
  door.semioCancelSpawnedJob!("b#9");
  door.semioCancelSpawnedJob!("b#404");
  expect(cancelled).toBe(1);
  unregister();
  door.semioCancelSpawnedJob!("b#9");
  expect(cancelled).toBe(1);
  uninstall();
});
