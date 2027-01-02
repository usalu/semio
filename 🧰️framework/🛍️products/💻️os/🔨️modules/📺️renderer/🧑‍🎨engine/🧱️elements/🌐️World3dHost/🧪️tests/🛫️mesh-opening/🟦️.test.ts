/** 🛫️ Mesh transfers a World starts before its canvas exists, checked against Lodash's independent selection of placed sources. */
import { expect, test } from "bun:test";
import keyBy from "lodash/keyBy";
import uniq from "lodash/uniq";
import { createWorldMeshLoading } from "../../⏳️mesh-loading/🟦️.ts";
import { createWorldMeshOpeningV1, worldOpeningMeshUrlsV1 } from "../../⏳️mesh-loading/🛫️opening/🟦️.ts";
import fixture from "../🧫️fixtures/🛫️mesh-opening.json";

for (const entry of fixture.cases) {
  test(entry.name, () => {
    const placed = keyBy(entry.instances, (instance: { id: string; meshId?: string }) => instance.meshId ?? instance.id);
    expect(worldOpeningMeshUrlsV1(entry.instances, entry.meshes)).toEqual(entry.urls);
    expect(uniq(entry.meshes.flatMap((mesh) => (mesh.url && placed[mesh.id] ? [mesh.url] : [])))).toEqual(entry.urls);
  });
}

function sources() {
  const opened: string[] = [], released: string[] = [], arrive = new Map<string, () => void>();
  const open = (url: string) => {
    opened.push(url);
    const ready = new Promise<void>((resolve) => arrive.set(url, resolve));
    return { ready, release: () => void released.push(url) };
  };
  return { opened, released, arrive, open };
}

test("a wanted source is held once and announced until it arrives", async () => {
  const loading = createWorldMeshLoading(), source = sources();
  const opening = createWorldMeshOpeningV1(loading, source.open);
  opening.want(["/a.glb"]);
  opening.want(["/a.glb"]);
  expect([source.opened, loading.getSnapshot().pending]).toEqual([["/a.glb"], 1]);
  source.arrive.get("/a.glb")!();
  await Bun.sleep(0);
  expect([loading.getSnapshot().pending, source.released]).toEqual([0, []]);
});

test("reconciling placed sources indexes the next roster once", () => {
  const { old, next, opened, released } = fixture.reconciliation;
  const loading = createWorldMeshLoading(), source = sources();
  const opening = createWorldMeshOpeningV1(loading, source.open);
  opening.want(old);
  const roster = [...next];
  roster.includes = () => { throw new Error("source reconciliation must not repeatedly scan the roster"); };
  opening.want(roster);
  expect(source.opened).toEqual(opened);
  expect(source.released).toEqual(released);
  expect(loading.getSnapshot().pending).toBe(uniq(next).length);
});

test("a source the scene drops is released", () => {
  const loading = createWorldMeshLoading(), source = sources();
  const opening = createWorldMeshOpeningV1(loading, source.open);
  opening.want(["/a.glb", "/b.glb"]);
  opening.want(["/b.glb"]);
  expect([source.released, loading.getSnapshot().pending]).toEqual([["/a.glb"], 1]);
});

test("after the handover every lease is returned and nothing more is opened", () => {
  const loading = createWorldMeshLoading(), source = sources();
  const opening = createWorldMeshOpeningV1(loading, source.open);
  opening.want(["/a.glb"]);
  opening.handover();
  opening.want(["/c.glb"]);
  expect([source.opened, source.released, loading.getSnapshot().pending]).toEqual([["/a.glb"], ["/a.glb"], 0]);
});


test("a retired opening cannot clear a later request for the same mesh", async () => {
  const loading = createWorldMeshLoading();
  const attempts: { ready: PromiseWithResolvers<void>; releases: number }[] = [];
  const opening = createWorldMeshOpeningV1(loading, () => {
    const attempt = { ready: Promise.withResolvers<void>(), releases: 0 };
    attempts.push(attempt);
    return { ready: attempt.ready.promise, release: () => { attempt.releases++; } };
  });
  opening.want(["/a.glb"]);
  opening.want([]);
  opening.want(["/a.glb"]);
  expect([attempts.length, attempts[0]!.releases, loading.getSnapshot().pending]).toEqual([2, 1, 1]);
  attempts[0]!.ready.resolve();
  await Promise.resolve();
  expect([attempts[1]!.releases, loading.getSnapshot().pending]).toEqual([0, 1]);
  attempts[1]!.ready.resolve();
  await Promise.resolve();
  expect(loading.getSnapshot().pending).toBe(0);
  opening.handover();
  opening.release();
  expect(attempts.map(attempt => attempt.releases)).toEqual([1, 1]);
});

test("a retained opening can stop and resume before the canvas and keeps its pause on handover", async () => {
  const law = fixture.pause;
  const loading = createWorldMeshLoading(), source = sources();
  const opening = createWorldMeshOpeningV1(loading, source.open);
  opening.want([law.source]);
  expect(loading.getSnapshot()).toEqual(law.readyBeforeCancel);
  const oldCompletion = source.arrive.get(law.source)!;
  loading.cancelPending();
  expect(source.released).toEqual([law.source]);
  expect(loading.getSnapshot()).toEqual(law.cancelledBeforeCanvas);
  expect(loading.sourcePaused(law.source)).toBe(true);
  oldCompletion();
  await Promise.resolve();
  expect(loading.getSnapshot()).toEqual(law.cancelledBeforeCanvas);
  loading.resumeCancelled();
  expect(source.opened.length).toBe(law.transfers);
  expect(loading.getSnapshot()).toEqual(law.readyBeforeCancel);
  loading.cancelPending();
  const releaseMounted = loading.holdSource(law.source);
  opening.handover();
  expect(loading.getSnapshot()).toEqual(law.handover);
  await Promise.resolve();
  expect(loading.sourcePaused(law.source)).toBe(true);
  loading.setSourcePaused(law.source, false);
  expect(loading.sourcePaused(law.source)).toBe(false);
  releaseMounted();
});

test("dropping a paused source leaves a later opening free to start", async () => {
  const law = fixture.pause;
  const loading = createWorldMeshLoading(), source = sources();
  const opening = createWorldMeshOpeningV1(loading, source.open);
  opening.want([law.source]);
  loading.cancelPending();
  opening.want([]);
  await Promise.resolve();
  expect(loading.sourcePaused(law.source)).toBe(false);
  opening.want([law.source]);
  expect(source.opened.length).toBe(law.transfers);
  expect(loading.getSnapshot()).toEqual(law.readyBeforeCancel);
  opening.release();
});


test("failure before the canvas exposes the exact source's retry and reopens it once", async () => {
  const law = fixture.recovery;
  const loading = createWorldMeshLoading();
  const attempts: { ready: PromiseWithResolvers<void>; releases: number }[] = [];
  const reset: string[] = [];
  const opening = createWorldMeshOpeningV1(loading, () => {
    const attempt = { ready: Promise.withResolvers<void>(), releases: 0 };
    attempts.push(attempt);
    return { ready: attempt.ready.promise, release: () => { attempt.releases++; } };
  }, url => reset.push(url));

  opening.want([law.source]);
  attempts[0]!.ready.reject(new Error("retained mesh unavailable"));
  await Promise.resolve();
  expect(loading.getSnapshot()).toEqual(law.failedBeforeCanvas);
  expect(attempts[0]!.releases).toBe(1);
  loading.retryFailed();
  expect(reset).toEqual([law.source]);
  expect(attempts).toHaveLength(law.transfers);
  expect(attempts[0]!.releases).toBe(1);
  expect(loading.getSnapshot()).toEqual(law.pendingAfterRetry);
  opening.handover();
  expect(attempts[1]!.releases).toBe(1);
});

test("failure from a retired opening cannot register a retry for its replacement", async () => {
  const law = fixture.recovery;
  const loading = createWorldMeshLoading();
  const receipts: PromiseWithResolvers<void>[] = [];
  const reset: string[] = [];
  const opening = createWorldMeshOpeningV1(loading, () => {
    const ready = Promise.withResolvers<void>();
    receipts.push(ready);
    return { ready: ready.promise, release() {} };
  }, url => reset.push(url));
  opening.want([law.source]);
  opening.want([]);
  opening.want([law.source]);
  receipts[0]!.reject(new Error("stale fault"));
  await Promise.resolve();
  expect(loading.getSnapshot()).toEqual(law.pendingAfterRetry);
  loading.retryFailed();
  expect(reset).toEqual([]);
  expect(receipts).toHaveLength(law.transfers);
  opening.release();
});

test("the final canvas departure reopens only the current roster", async () => {
  const { before, next, noOwnerPending, openingPending } = fixture.detachment;
  const loading = createWorldMeshLoading(), source = sources();
  const opening = createWorldMeshOpeningV1(loading, source.open);
  opening.want([before]);
  const first = opening.handover();
  const replacement = opening.handover();
  opening.want([next]);
  first();
  first();
  await Promise.resolve();
  expect(source.opened).toEqual([before]);
  expect(loading.getSnapshot().pending).toBe(noOwnerPending);

  replacement();
  await Promise.resolve();
  expect(source.opened).toEqual([before, next]);
  expect(loading.getSnapshot().pending).toBe(openingPending);
  const close = opening.handover();
  close();
  opening.release();
  await Promise.resolve();
  expect(source.opened).toEqual([before, next]);
  expect(source.released).toEqual([before, next]);
});
