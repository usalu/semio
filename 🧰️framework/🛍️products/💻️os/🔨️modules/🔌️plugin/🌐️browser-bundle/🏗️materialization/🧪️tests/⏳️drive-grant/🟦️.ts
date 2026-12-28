/** ⏳️ Law: an actor that answers more-work with nothing gives its lane back within the wall granted to the crossing,
 * however far its own operation deadline lies; work that produces something still drains over several crossings. */
import { expect, test } from "bun:test";
import { SHARD_TURN_DRIVE_STEP_CEILING, SHARD_TURN_GUEST_COST_MS } from "../../🧾️contract/🟦️.ts";
import { shardWorkerDrivePacingSource } from "../../🧵️shard-worker-source/🚦️request-beats-and-drive-pacing/🟦️.ts";
import { shardWorkerMessageHandlerSource } from "../../🧵️shard-worker-source/📨️message-handler/🟦️.ts";

const handler = shardWorkerMessageHandlerSource();
const crossing = handler.slice(Math.min(handler.indexOf("const originalDriveSource"), handler.indexOf("let result = await actor.api.poll(admitted")), handler.indexOf("timings.guestLeftAtEpochMs"));
const run = new (Object.getPrototypeOf(async () => {}).constructor as FunctionConstructor)("world", `
  const { actor, msg, admitted, timings, actorId, actors } = world;
  const DRIVE_STEP_CEILING = ${SHARD_TURN_DRIVE_STEP_CEILING}, GUEST_TURN_COST_MS = ${SHARD_TURN_GUEST_COST_MS}, inputMark = 0;
  const hostInputMoved = () => false, driveYield = async () => {};
  ${shardWorkerDrivePacingSource()}
  ${crossing}
  return { driveStopped, drivePolls };
`) as unknown as (world: unknown) => Promise<{ driveStopped: string; drivePolls: number }>;

const silent = { uiPatches: [], effects: [], status: { tag: "more-work" }, commandIngress: { tag: "idle" }, coldPairIngress: { tag: "idle" } };

const drive = async (turnCostUs: bigint, wallMs: number, carriesAfter = Number.POSITIVE_INFINITY) => {
  let clock = 0n, polls = 0;
  const actor = { activationGeneration: 1n, api: {
    originalSource: { deadlineUs: 600_000_000n, fuelRemaining: 1, operationClockUs: () => clock },
    poll: async () => { clock += turnCostUs; polls++; return polls > carriesAfter ? { ...silent, effects: [{}] } : silent; },
  } };
  const outcome = await run({ actor, msg: { budget: { wallMs }, batched: false, activationGeneration: 1n }, admitted: [], timings: {}, actorId: "a", actors: new Map([["a", actor]]) });
  return { ...outcome, heldMs: Number(clock) / 1000 };
};

test("an empty more-work gives the lane back within the granted wall", async () => {
  const slow = await drive(9_600n, 100);
  expect(slow.driveStopped).toBe("budget");
  expect(slow.heldMs).toBeLessThanOrEqual(100 + 9.6);
  const short = await drive(9_600n, 4);
  expect(short.heldMs).toBeLessThanOrEqual(2 * 9.6);
});

test("while a started job is out an empty more-work gives the lane back within 4 ms, and its completion restores the grant", async () => {
  let clock = 0n;
  const actor = { activationGeneration: 1n, awaitedJobs: new Set(["7"]), api: {
    originalSource: { deadlineUs: 600_000_000n, fuelRemaining: 1, operationClockUs: () => clock },
    poll: async () => { clock += 500n; return silent; },
  } };
  const crossingWith = async (events: readonly unknown[]) => {
    const from = clock;
    const outcome = await run({ actor, msg: { budget: { wallMs: 100 }, batched: false, activationGeneration: 1n, events }, admitted: events, timings: {}, actorId: "a", actors: new Map([["a", actor]]) });
    return { ...outcome, heldMs: Number(clock - from) / 1000 };
  };
  const waiting = await crossingWith([]);
  expect(waiting.driveStopped).toBe("budget");
  expect(waiting.heldMs).toBeLessThanOrEqual(4.5);
  expect((await crossingWith([{ kind: "job-completed", payload: { job: 7n } }])).heldMs).toBeGreaterThan(90);
  expect(handler).toMatch(/case "startJob":[^}]*awaitedJobs[^}]*\.add\(String\(msg\.job\)\)/);
});

test("cheap empty polls stop at the step ceiling and work that shows is carried at once", async () => {
  expect((await drive(1n, 100)).driveStopped).toBe("steps");
  const carried = await drive(9_600n, 100, 3);
  expect(carried.driveStopped).toBe("carried");
  expect(carried.drivePolls).toBe(3);
});
