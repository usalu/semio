import { expect, test } from "bun:test";
import { followCombinedReleaseV1 } from "./bim-combined-release-follow.ts";

const id = "20270101T115020337Z-989-twkiah";
const command = "repo tools exec --light bun -- ./ticket/bim-ifc-direct-continuation.ts --run 63bc94f44fbc4bfd00362ec7bbbe5a543ea514594992e1daf962565fa567035a 25ed5c3d738f83819ed7f23a77f3f3a16148206e84644dcc6f3acba32810a49b";
const input = () => ({ id, command, signal: new AbortController().signal });
const running = { id, version: 1, pid: 989, command: command.slice(0, -66), state: "running" };
const finished = { ...running, state: "finished", exitCode: 0 };
const preview = "a".repeat(64);

test("follows exact terminal success before taking the canonical lease and hashing preview", async () => {
  const events: string[] = [];
  let reads = 0;
  const result = await followCombinedReleaseV1(input(), {
    async readRun() { const row = reads++; return row < 3 ? [running, undefined, running][row] : finished; },
    async alive(pid) { expect(pid).toBe(989); return true; },
    async wait() { events.push("wait"); },
    async lease(body) { events.push("lease"); return body(); },
    async previewPin() { events.push("preview"); return preview; },
    async launch(pin) { events.push("launch"); expect(pin).toBe(preview); return "evidence"; },
  });
  expect(result).toBe("evidence");
  expect(events).toEqual(["wait", "wait", "wait", "lease", "preview", "launch"]);
});

test("refuses failed and identity-mismatched records without touching source authority", async () => {
  for (const [run, reason] of [[{ ...finished, exitCode: 1 }, "did not finish successfully"], [{ ...finished, command: "unrelated" }, "run command"], [{ ...finished, pid: 993 }, "run identity"]] as const) {
    await expect(followCombinedReleaseV1(input(), {
      async readRun() { return run; }, async alive() { return false; }, async wait() {},
      async lease() { throw Error("unexpected lease"); }, async previewPin() { throw Error("unexpected preview"); },
      async launch() { throw Error("unexpected launch"); },
    })).rejects.toThrow(reason);
  }
});

test("rechecks a vanished process for a just-published terminal result and observes cancellation", async () => {
  let reads = 0;
  let launches = 0;
  const ports = {
    async readRun() { return reads++ === 0 ? running : finished; },
    async alive() { return false; }, async wait() {},
    async lease<T>(body: () => Promise<T>) { return body(); },
    async previewPin() { return preview; }, async launch() { launches++; },
  };
  await followCombinedReleaseV1(input(), ports);
  expect(launches).toBe(1);
  const controller = new AbortController();
  const stopped = { ...ports, async readRun() { return running; }, async alive() { return true; }, async wait() { controller.abort(new Error("cancelled watcher")); } };
  await expect(followCombinedReleaseV1({ ...input(), signal: controller.signal }, stopped)).rejects.toThrow("cancelled watcher");
  expect(launches).toBe(1);
  await expect(followCombinedReleaseV1(input(), { ...ports, async readRun() { return running; } })).rejects.toThrow("no live process");
});
