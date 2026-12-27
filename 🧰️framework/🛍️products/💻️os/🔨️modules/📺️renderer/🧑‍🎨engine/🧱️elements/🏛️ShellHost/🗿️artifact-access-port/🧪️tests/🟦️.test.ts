import { expect, test } from "bun:test";
import { createdArtifactIdV1, createShellArtifactAccessV1, SHELL_ARTIFACT_ALREADY_APPLIED_V1, type ShellArtifactBridgeV1, type ShellArtifactChildV1, composedContentV1, composedRevisionV1 } from "../🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { createCreationProgressV1 } from "../../⏳️creation-progress/🟦️.ts";

function fake(fault?: string, closed: typeof fixtures.closed = fixtures.closed) {
  const applied: [string, unknown][] = [];
  const listeners = new Set<() => void>();
  let revision = 0;
  const instances = [...fixtures.instances];
  const kept: string[] = [];
  const spawned: number[] = [];
  const discarded: number[] = [];
  const released: string[] = [];
  const unstorable = new Set<string>();
  const sessions: string[] = [];
  const pauses: number[] = [];
  const shared = { failures: [] as string[], readOnly: [] as string[], unsent: false, children: [] as ShellArtifactChildV1[] };
  const start = (documentId: string, kind: string, name: string, spaceId = "local") => {
    const instance = { pluginId: "a", instanceId: instances.length + 1, kind, name, spaceId, writable: !shared.readOnly.includes(spaceId), documentId };
    instances.push(instance);
    return instance;
  };
  const bridge: ShellArtifactBridgeV1 = {
    instances: () => instances.filter((row) => !discarded.includes(row.instanceId)),
    closed: () => closed.filter((entry) => !instances.some((row) => row.documentId === entry.documentId)),
    open: async (documentId) => start(documentId, "note", "Kept"),
    openShared: async ({ spaceId, artifactId, kind }) => {
      sessions.push(`${spaceId}/${artifactId}`);
      return shared.failures.shift() ?? start(artifactId, kind, "Shared", spaceId);
    },
    mayShare: () => true,
    unsent: () => shared.unsent,
    pause: async (milliseconds) => { pauses.push(milliseconds); },
    claim: async (instance, documentId) => { instances.find((row) => row.instanceId === instance.instanceId)!.documentId = documentId; return null; },
    release: async (instance) => { released.push(instances.find((row) => row.instanceId === instance.instanceId)!.documentId); discarded.push(instance.instanceId); },
    creatable: () => ["s.note", "s.sheet"],
    spawn: async (kind, name) => {
      if (kind !== "note") return "kind";
      spawned.push(1);
      return start(`new-${spawned.length}`, kind, name);
    },
    keep: async (instance) => { kept.push(instances.find((row) => row.instanceId === instance.instanceId)!.documentId); },
    discard: async (instance) => { discarded.push(instance.instanceId); },
    describe: async (instance) => ({ members: [], initial: fixtures.initial, mutations: [{ id: `set-${instance.kind}` }] }),
    title: (kind) => `Title of ${kind}`,
    identity: async (instance) => ({ documentId: instances.find((row) => row.instanceId === instance.instanceId)!.documentId, revision: String(revision) }),
    content: async () => ({ revision }),
    children: async () => shared.children,
    apply: async (_instance, transactionId, mutation) => {
      if (fault !== undefined) return fault;
      if (applied.some(([id]) => id === transactionId)) return SHELL_ARTIFACT_ALREADY_APPLIED_V1;
      applied.push([transactionId, mutation]);
      revision += 1;
      return null;
    },
    publish: async (instance) => {
      if (unstorable.has(instances.find((row) => row.instanceId === instance.instanceId)!.documentId)) throw new Error("natural-file.archive-not-persisted");
      for (const listener of listeners) listener();
    },
    subscribe: (_instance, changed) => { listeners.add(changed); return () => void listeners.delete(changed); },
  };
  return { bridge, applied, listeners, kept, discarded, released, unstorable, sessions, pauses, shared };
}
const control = { signal: new AbortController().signal, progress: async () => {}, opening: async () => {} };

test("cancel during the program start keeps nothing and answers cancelled", async () => {
  let due = () => {}, release = () => {};
  const creations = createCreationProgressV1({ setTimer: (run) => (due = run), clearTimer: () => {} });
  const discarded: unknown[] = [], kept: unknown[] = [];
  const bridge = { instances: () => [], closed: () => [], title: () => "Drawing", spawn: () => new Promise((resolve) => { release = () => resolve({ instanceId: 1 }); }), discard: async (i: unknown) => void discarded.push(i), keep: async () => void kept.push(1) };
  const run = createShellArtifactAccessV1(bridge as never, creations).write([{ op: "create", mutationId: "m", kind: "s.draw.drawing", name: "Poster", inputs: {} }], { signal: new AbortController().signal, progress: async () => {}, opening: async () => {} });
  await new Promise((resolve) => setTimeout(resolve, 10));
  due();
  creations.cancel(creations.running()[0]!.id);
  release();
  expect(await run).toEqual([{ mutationId: "m", code: "cancelled" }]);
  expect([discarded.length, kept.length, creations.running().length]).toEqual([1, 0, 0]);
});

for (const row of fixtures.list as { spaceId?: string; artifactIds: string[] }[]) test(`list ${row.spaceId ?? "all spaces"}`, async () => {
  const entries = await createShellArtifactAccessV1(fake().bridge).list(row.spaceId) as { artifact: { artifactId: string } }[];
  expect(entries.map((entry) => entry.artifact.artifactId)).toEqual(row.artifactIds);
});

for (const row of fixtures.writes as any[]) test(row.name, async () => {
  const { bridge, applied, kept } = fake(row.fault);
  const port = createShellArtifactAccessV1(bridge);
  if (row.repeat) await port.write([row.write], control);
  expect(await port.write([row.write], control)).toEqual([row.answer]);
  expect(applied).toEqual(row.applied);
  if (row.kept !== undefined) expect(kept).toEqual(row.kept);
});

test("a watch follows each change and stops", async () => {
  const { bridge, listeners } = fake();
  const port = createShellArtifactAccessV1(bridge);
  const seen: string[] = [];
  const reading = await port.read({ $schema: "artifact", spaceId: "s", artifactId: "x", kind: "note", pin: "live" }, (snapshot) => seen.push(snapshot.revision), control);
  await port.write([fixtures.writes[0]!.write as never], control);
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect([reading.snapshot.revision, seen]).toEqual(["0", ["1"]]);
  reading.stop();
  expect(listeners.size).toBe(0);
});

for (const row of fixtures.describe as any[]) test(row.name, async () => {
  const { bridge, discarded } = fake();
  const answer = createShellArtifactAccessV1(bridge).describe(row.target, control);
  if (row.refused !== undefined) await expect(answer).rejects.toThrow(row.refused);
  else expect(await answer).toEqual(row.value);
  expect(discarded.length).toBe(row.discarded ?? 0);
});

test("two replicas that run one create make the same artifact", async () => {
  const { write, artifactId, transactionIds } = fixtures.replicas;
  const replicas = [fake(), fake()];
  for (const replica of replicas) {
    expect(await createShellArtifactAccessV1(replica.bridge).write([write as never], control)).toEqual([{ mutationId: write.mutationId, artifactId, revision: "1", duplicate: false }]);
    expect(replica.applied.map(([id]) => id)).toEqual(transactionIds);
  }
  expect(await createdArtifactIdV1("local", write.mutationId)).toBe(artifactId);
  expect(await createdArtifactIdV1("other", write.mutationId)).not.toBe(artifactId);
});

for (const row of fixtures.residency as { name: string; watch?: string[]; unsaved?: string; steps: string[]; released: string[] }[]) test(row.name, async () => {
  const ids = [...new Set([...(row.watch ?? []), ...(row.unsaved === undefined ? [] : [row.unsaved]), ...row.steps])];
  const { bridge, released, unstorable } = fake(undefined, ids.map((documentId) => ({ ...fixtures.closed[0]!, documentId })));
  const port = createShellArtifactAccessV1(bridge);
  const reference = (artifactId: string) => ({ $schema: "artifact" as const, spaceId: "local", artifactId, kind: "note", pin: "live" as const });
  for (const artifactId of row.watch ?? []) await port.read(reference(artifactId), () => {}, control);
  if (row.unsaved !== undefined) {
    unstorable.add(row.unsaved);
    await port.write([{ op: "update", mutationId: "u", artifactId: row.unsaved, mutation: "set", inputs: {} }], control);
  }
  for (const artifactId of row.steps) await port.read(reference(artifactId), null, control);
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(released).toEqual(row.released);
});

test("the kinds that can be created are offered when the space has none", async () => {
  expect(await createShellArtifactAccessV1({ ...fake().bridge, instances: () => [], closed: () => [] }).kinds()).toEqual(["s.note", "s.sheet"]);
});

const settled = () => new Promise((resolve) => setTimeout(resolve, 0));

for (const row of fixtures.shared as any[]) test(row.name, async () => {
  const world = fake();
  Object.assign(world.shared, { failures: [...(row.failures ?? [])], readOnly: row.readOnly ?? [], unsent: row.unsent === true });
  let opening = 0;
  const port = createShellArtifactAccessV1(world.bridge);
  expect(await port.write(row.writes, { ...control, opening: async () => { opening += 1; } })).toEqual(row.answers);
  await settled();
  expect([world.sessions, world.released, opening, world.pauses]).toEqual([row.opened, row.released, row.opening, row.pauses ?? []]);
  if (row.releasedAfterAcknowledge !== undefined) {
    world.shared.unsent = false;
    for (const listener of [...world.listeners]) listener();
    expect(world.released).toEqual(row.releasedAfterAcknowledge);
  }
});

test("a watched hub artifact keeps its session until the watch stops", async () => {
  const world = fake();
  const port = createShellArtifactAccessV1(world.bridge);
  const reading = await port.read(fixtures.sharedRead.artifact as never, () => {}, control);
  await settled();
  expect(world.released).toEqual([]);
  reading.stop();
  expect(world.released).toEqual(fixtures.sharedRead.released);
});

test("cancelling while a hub session opens ends the wait and releases the late session", async () => {
  const world = fake();
  let finish!: () => void;
  let ended = false;
  const gate = new Promise<void>((resolve) => { finish = resolve; });
  const open = world.bridge.openShared;
  const port = createShellArtifactAccessV1({ ...world.bridge, openShared: async (artifact, signal) => { signal.addEventListener("abort", () => { ended = true; }); await gate; return open(artifact, signal); } });
  const cancel = new AbortController();
  const reading = port.read(fixtures.sharedRead.artifact as never, null, { signal: cancel.signal, opening: async () => {} });
  await settled();
  cancel.abort();
  await expect(reading).rejects.toThrow();
  finish();
  await settled();
  expect([ended, world.released]).toEqual([true, fixtures.sharedRead.released]);
});

for (const row of fixtures.composed as any[]) test(row.name, async () => {
  expect(composedContentV1(row.content, row.children)).toEqual(row.value);
  expect((await composedRevisionV1("3", row.children)) === "3").toBe(row.children.length === 0);
});

test("a change of a composed child reaches the watch although the document's own revision stays", async () => {
  const world = fake();
  world.shared.children = [{ slot: "content", childId: "c", value: { nodes: [] } }];
  const port = createShellArtifactAccessV1(world.bridge);
  const seen: unknown[] = [];
  const reading = await port.read({ $schema: "artifact", spaceId: "s", artifactId: "x", kind: "note", pin: "live" }, (snapshot) => seen.push(snapshot.content), control);
  await settled();
  world.shared.children = [{ slot: "content", childId: "c", value: { nodes: ["n"] } }];
  for (const listener of [...world.listeners]) listener();
  await settled();
  expect(seen).toEqual([{ revision: 0, "content/nodes": ["n"] }]);
  reading.stop();
});
