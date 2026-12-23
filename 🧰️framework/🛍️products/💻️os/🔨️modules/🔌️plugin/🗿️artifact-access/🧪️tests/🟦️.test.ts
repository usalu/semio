import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { answerArtifactRequestV1, ArtifactAccessErrorV1, releaseArtifactWatchesV1, type ArtifactAccessPortV1 } from "../🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };

for (const scenario of fixtures.cases as any[]) test(scenario.name, async () => {
  const calls: string[] = [];
  const replies: unknown[] = [];
  const watches = new Map<string, () => void>();
  let notify: ((revision: string) => void) | undefined;
  const port: ArtifactAccessPortV1 = {
    async kinds() { calls.push("kinds"); return ["s.note.note"]; },
    async list() { calls.push("list"); if (scenario.failing) throw new Error("offline"); return [{ artifactId: "x", kind: "k", name: "X" }]; },
    async read(artifact, changed, control) {
      calls.push(`read:${artifact.artifactId}`);
      if (scenario.opening) await control.opening();
      if (scenario.closed) throw new ArtifactAccessErrorV1("unavailable", "closed");
      if (changed) notify = revision => changed({ artifact, revision, content: { n: 1 } });
      return { snapshot: { artifact, revision: "r1", content: { n: 1 } }, stop: () => calls.push(`stop:${artifact.artifactId}`) };
    },
    async describe(target) { calls.push(`describe:${target.artifact?.artifactId ?? target.kind}`); return scenario.replies[0].value; },
    mayWrite: write => write.artifactId !== "locked",
    async write(writes, control) { if (scenario.opening) await control.opening(); calls.push(`write:${writes.map(write => write.mutationId).join(",")}`); await control.progress(writes.length, writes.length); return writes.map(write => ({ mutationId: write.mutationId, artifactId: "new", revision: "r1" })); },
  };
  const answered = await answerArtifactRequestV1({
    payload: new TextEncoder().encode(JSON.stringify(scenario.request)), owner: "p:1", capabilities: scenario.capabilities,
    port: scenario.port === false ? undefined : port, watches, reply: async (action, args) => { expect(action).toBe("artifactAnswer"); replies.push(args); return true; },
  });
  for (const revision of scenario.changes ?? []) notify!(revision);
  await Promise.resolve();
  expect(answered).toBe(scenario.replies.length > 0);
  expect(replies).toEqual(scenario.replies);
  expect(calls).toEqual(scenario.calls);
  expect(watches.size).toBe(scenario.watching ?? 0);
  const validate = new Ajv2020({ strict: false }).addSchema(schema).getSchema(`${schema.$id}#/$defs/request`)!;
  expect(validate(scenario.request)).toBe(answered);
});

test("a watch ends when its instance is gone", async () => {
  const watches = new Map<string, () => void>();
  let stopped = 0;
  const artifact = { $schema: "artifact", spaceId: "s", artifactId: "x", kind: "k", pin: "live" } as const;
  await answerArtifactRequestV1({
    payload: new TextEncoder().encode(JSON.stringify({ requestId: "r", responseAction: "a", op: "read", artifact, watch: true })), owner: "p:1", capabilities: ["artifact-read"], watches, reply: async () => false,
    port: { kinds: async () => [], describe: async () => null, list: async () => [], mayWrite: () => false, write: async () => [], read: async () => ({ snapshot: { artifact, revision: "r1", content: null }, stop: () => { stopped += 1; } }) },
  });
  expect([watches.size, stopped]).toEqual([0, 1]);
});

test("cancel stops a running write at its next step", async () => {
  const watches = new Map<string, () => void>();
  const replies: unknown[] = [];
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const port: ArtifactAccessPortV1 = {
    kinds: async () => [], describe: async () => null, list: async () => [], mayWrite: () => true, read: async () => { throw new Error("unused"); },
    async write(writes, control) {
      await gate;
      return control.signal.aborted ? [] : writes.map(write => ({ mutationId: write.mutationId }));
    },
  };
  const ask = (request: unknown) => answerArtifactRequestV1({ payload: new TextEncoder().encode(JSON.stringify(request)), owner: "p:1", capabilities: ["artifact-write"], port, watches, reply: async (_action, args) => { replies.push(args); return true; } });
  const written = ask({ requestId: "w", responseAction: "a", op: "write", writes: [{ op: "update", mutationId: "m", artifactId: "x", mutation: "set", inputs: {} }] });
  await Promise.resolve();
  await Promise.resolve();
  await ask({ requestId: "c", responseAction: "a", op: "cancel", cancelId: "w" });
  release();
  await written;
  expect(replies).toEqual([{ requestId: "c", ok: true, value: null }, { requestId: "w", ok: true, value: [] }]);
  expect(watches.size).toBe(0);
});

test("the watches of a requester that is gone are released", () => {
  const stopped: string[] = [];
  const watches = new Map(["p:1", "p:2"].map((owner) => [`${owner}\u0000read:n`, () => void stopped.push(owner)]));
  releaseArtifactWatchesV1(watches, (owner) => owner === "p:2");
  expect([stopped, watches.size]).toEqual([["p:2"], 1]);
});

test("unwatch ends a read that is still opening, which then answers nothing", async () => {
  const watches = new Map<string, () => void>();
  const replies: unknown[] = [];
  const artifact = { $schema: "artifact", spaceId: "h", artifactId: "x", kind: "k", pin: "live" } as const;
  const port: ArtifactAccessPortV1 = {
    kinds: async () => [], describe: async () => null, list: async () => [], mayWrite: () => true, write: async () => [],
    read: (_artifact, _changed, control) => new Promise((_, reject) => control.signal.addEventListener("abort", () => reject(control.signal.reason))),
  };
  const ask = (request: unknown) => answerArtifactRequestV1({ payload: new TextEncoder().encode(JSON.stringify(request)), owner: "p:1", capabilities: ["artifact-read"], port, watches, reply: async (_action, args) => { replies.push(args); return true; } });
  const reading = ask({ requestId: "read:n", responseAction: "a", op: "read", artifact, watch: true, progress: true });
  await ask({ requestId: "u", responseAction: "a", op: "unwatch", watchId: "read:n" });
  await reading;
  expect(replies).toEqual([{ requestId: "u", ok: true, value: null }]);
  expect(watches.size).toBe(0);
});
