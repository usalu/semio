/** 🧾️ Fences committed World correlation against the producer's neutral lane-hash vectors. */
import { expect, test } from "bun:test";
import { utf8ByteLength } from "./🟦️.ts";
import { hostContinuations } from "@semio-tech/framework/async/continuation";
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { createWorldLaneVerificationV1, scheduleWorldLaneVerificationV1, worldCommittedLaneRevisionV1, worldWithCommittedLaneRevisionV1 } from "./world-committed.ts";
import { world3dSceneFromLanes } from "@semio-tech/framework";
import fixture from "./world-committed.json";

test("correlation needs matching complete meshes and instances", () => {
  const spine = { ...fixture.spine, committedRevision: fixture.revision };
  const texts = new Map(Object.entries(fixture.laneTexts));
  for (const ref of spine.lanes.filter(lane => lane.lane === "meshes" || lane.lane === "instances")) {
    const text = texts.get(`framework.scene.world3d.${ref.lane}`)!;
    expect(new TextEncoder().encode(text).length).toBe(ref.bytes);
    expect(windowResourceTextDigest([text])).toBe(ref.hash);
  }
  expect(worldCommittedLaneRevisionV1(spine, texts)).toBe(fixture.revision);
  const assembled = world3dSceneFromLanes(spine, texts);
  expect(worldWithCommittedLaneRevisionV1(assembled, spine, texts).committedRevision).toBe(fixture.revision);
  const stale = new Map(texts); stale.set("framework.scene.world3d.meshes", texts.get("framework.scene.world3d.meshes")!.replace("box", "fox"));
  expect(worldCommittedLaneRevisionV1(spine, stale)).toBeUndefined();
  const staleScene = world3dSceneFromLanes(spine, stale);
  const rejected = worldWithCommittedLaneRevisionV1(staleScene, spine, stale);
  expect(rejected.committedRevision).toBeUndefined();
  expect(rejected.meshesJson).toBe(staleScene.meshesJson);
  const missing = new Map(texts); missing.delete("framework.scene.world3d.instances");
  expect(worldCommittedLaneRevisionV1(spine, missing)).toBeUndefined();
  expect(worldCommittedLaneRevisionV1({ ...spine, lanes: [...spine.lanes, spine.lanes[0]!] }, texts)).toBeUndefined();
  expect(worldCommittedLaneRevisionV1({ ...spine, committedRevision: undefined }, texts)).toBeUndefined();
  expect(worldCommittedLaneRevisionV1({ ...spine, committedRevision: "A".repeat(64) }, texts)).toBeUndefined();
});

test("correlation refuses over-budget inputs without hashing or copying them", () => {
  const long = "x".repeat(fixture.limit + 1);
  const spine = { ...fixture.spine, committedRevision: fixture.revision, lanes: fixture.spine.lanes.map(ref => ref.lane === "meshes" ? { ...ref, bytes: long.length } : ref) };
  const texts = new Map(Object.entries(fixture.laneTexts)); texts.set("framework.scene.world3d.meshes", long);
  expect(worldCommittedLaneRevisionV1(spine, texts)).toBeUndefined();
});


test("large lane verification advances in bounded turns across surrogate boundaries", () => {
  const mesh = "[" + fixture.large.unit.repeat(fixture.large.repeat) + "]", instances = fixture.large.instances;
  const texts = new Map([["framework.scene.world3d.meshes", mesh], ["framework.scene.world3d.instances", instances]]);
  const spine = { committedRevision: fixture.revision, lanes: [
    { lane: "meshes", bytes: new TextEncoder().encode(mesh).length, hash: windowResourceTextDigest([mesh]) },
    { lane: "instances", bytes: new TextEncoder().encode(instances).length, hash: windowResourceTextDigest([instances]) },
  ] };
  const verifier = createWorldLaneVerificationV1(spine, texts)!;
  expect(worldCommittedLaneRevisionV1(spine, texts)).toBeUndefined();
  let previous = 0, turns = 0, result;
  do { result = verifier.advance(fixture.large.maxCodeUnitsPerTurn); expect(result.completedBytes).toBeGreaterThanOrEqual(previous); expect(result.completedBytes - previous).toBeLessThanOrEqual(fixture.large.maxCodeUnitsPerTurn * 3); previous = result.completedBytes; turns++; } while (result.kind === "pending" && turns < 2000);
  expect(result.kind).toBe("verified"); expect(turns).toBeGreaterThan(1);
  const scene = world3dSceneFromLanes({ cameraJson: "{}", meshesJson: "", instancesJson: "", selectionJson: "{}", ...spine }, texts);
  expect(worldWithCommittedLaneRevisionV1(scene, spine, texts, verifier).committedRevision).toBe(fixture.revision);
  const changed = new Map(texts); changed.set("framework.scene.world3d.instances", "[{\"id\":\"😃\"}]");
  expect(worldWithCommittedLaneRevisionV1(scene, spine, changed, verifier).committedRevision).toBeUndefined();
  verifier.cancel();
  expect(worldWithCommittedLaneRevisionV1(scene, spine, texts, verifier).committedRevision).toBeUndefined();
});

test("cancelled or superseded work never publishes a late result", () => {
  const text = "a😀".repeat(10000);
  const texts = new Map([["framework.scene.world3d.meshes", text], ["framework.scene.world3d.instances", "[]"]]);
  const spine = { committedRevision: fixture.revision, lanes: [
    { lane: "meshes", bytes: new TextEncoder().encode(text).length, hash: windowResourceTextDigest([text]) },
    { lane: "instances", bytes: 2, hash: windowResourceTextDigest(["[]"]) },
  ] };
  const verifier = createWorldLaneVerificationV1(spine, texts)!;
  expect(verifier.advance(3).kind).toBe("pending");
  expect(verifier.matches({ ...spine }, texts)).toBe(false);
  verifier.cancel(); verifier.cancel();
  expect(verifier.advance(3).kind).toBe("cancelled");
  expect(verifier.matches(spine, texts)).toBe(false);
});


test("scheduled verification yields progress and cancelled work cannot publish", () => {
  const text = "😀x".repeat(8000);
  const texts = new Map([["framework.scene.world3d.meshes", text], ["framework.scene.world3d.instances", "[]"]]);
  const spine = { committedRevision: fixture.revision, lanes: [
    { lane: "meshes", bytes: new TextEncoder().encode(text).length, hash: windowResourceTextDigest([text]) },
    { lane: "instances", bytes: 2, hash: windowResourceTextDigest(["[]"]) },
  ] };
  const queue = new Map<number, () => void>(); let nextId = 0, delivered = 0; const progress: number[] = [];
  const schedule = (run: () => void) => {
    const id = ++nextId;
    queue.set(id, run);
    return () => { queue.delete(id); };
  };
  const verifier = createWorldLaneVerificationV1(spine, texts)!;
  const cancel = scheduleWorldLaneVerificationV1(verifier, () => { delivered++; }, schedule, value => progress.push(value.completedBytes));
  const first = queue.entries().next().value!; queue.delete(first[0]); first[1]();
  expect(progress.length).toBe(1); expect(progress[0]).toBeGreaterThan(0); expect(delivered).toBe(0);
  const stale = [...queue.values()][0]!; cancel(); cancel(); expect(queue.size).toBe(0); stale();
  expect(delivered).toBe(0); expect(verifier.matches(spine, texts)).toBe(false);
  const done = createWorldLaneVerificationV1(spine, texts)!;
  const finish = scheduleWorldLaneVerificationV1(done, () => { delivered++; }, schedule);
  let turns = 0; while (queue.size && turns++ < 100) { const entry = queue.entries().next().value!; queue.delete(entry[0]); entry[1](); }
  expect(delivered).toBe(1); expect(done.matches(spine, texts)).toBe(true);
  finish(); expect(done.matches(spine, texts)).toBe(false);
});


test("lane UTF-8 length matches TextEncoder for paired and unpaired surrogates", () => {
  for (const text of ["a😀b", "a\ud800x", "a\ud800", "a\udc00x", "\ud800\ud800\udc00"]) expect(utf8ByteLength(text)).toBe(new TextEncoder().encode(text).length);
});


test("incremental verification agrees with an independent byte-wise oracle for unpaired surrogates", () => {
  const mesh = ("x\ud800y\udc00😀".repeat(5000)) + "\ud800", instances = "[]";
  const digest = (text: string) => { let hash = 0xcbf29ce484222325n; for (const byte of Buffer.from(text, "utf8")) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n); return hash.toString(16).padStart(16, "0"); };
  const texts = new Map([["framework.scene.world3d.meshes", mesh], ["framework.scene.world3d.instances", instances]]);
  const spine = { committedRevision: fixture.revision, lanes: [
    { lane: "meshes", bytes: Buffer.byteLength(mesh), hash: digest(mesh) },
    { lane: "instances", bytes: Buffer.byteLength(instances), hash: digest(instances) },
  ] };
  const verifier = createWorldLaneVerificationV1(spine, texts)!; let step;
  do { step = verifier.advance(3); } while (step.kind === "pending");
  expect(step.kind).toBe("verified"); expect(verifier.matches(spine, texts)).toBe(true); verifier.cancel();
});

test("live World verification uses the shared host queue and releases cancelled work", async () => {
  const mesh = "[" + JSON.stringify(fixture.large.unit.repeat(fixture.large.repeat)) + "]";
  const instances = fixture.large.instances;
  const texts = new Map([["framework.scene.world3d.meshes", mesh], ["framework.scene.world3d.instances", instances]]);
  const spine = { committedRevision: fixture.revision, lanes: [
    { lane: "meshes", bytes: Buffer.byteLength(mesh), hash: windowResourceTextDigest([mesh]) },
    { lane: "instances", bytes: Buffer.byteLength(instances), hash: windowResourceTextDigest([instances]) },
  ] };
  const expectedPending = hostContinuations.pending();
  const abandoned = createWorldLaneVerificationV1(spine, texts)!;
  let cancelledDelivered = false;
  const cancel = scheduleWorldLaneVerificationV1(abandoned, () => { cancelledDelivered = true; });
  try {
    expect(hostContinuations.pending()).toBe(expectedPending + 1);
    cancel();
    expect(hostContinuations.pending()).toBe(expectedPending);
    expect(abandoned.advance().kind).toBe("cancelled");
  } finally { cancel(); }

  const active = createWorldLaneVerificationV1(spine, texts)!;
  const complete = Promise.withResolvers<ReturnType<typeof createWorldLaneVerificationV1>>();
  const retire = scheduleWorldLaneVerificationV1(active, complete.resolve);
  try {
    await hostContinuations.yieldContinuation();
    expect(active.matches(spine, texts)).toBe(false);
    expect(hostContinuations.pending()).toBe(expectedPending + 1);
    expect(await complete.promise).toBe(active);
    expect(active.matches(spine, texts)).toBe(true);
    expect(cancelledDelivered).toBe(false);
    expect(hostContinuations.pending()).toBe(expectedPending);
  } finally { retire(); }
});
