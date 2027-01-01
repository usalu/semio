/** 🛫️ Mesh transfers a World starts before its canvas exists, checked against Lodash's independent selection of placed sources. */
import { expect, test } from "bun:test";
import keyBy from "lodash/keyBy";
import uniq from "lodash/uniq";
import { createWorldMeshLoading } from "../../⏳️mesh-loading/🟦️.ts";
import { createWorldMeshOpeningV1, worldOpeningMeshUrlsV1 } from "../../⏳️mesh-loading/🛫️opening/🟦️.ts";
import fixture from "../🧫️fixtures/🛫️mesh-opening.json";

for (const entry of fixture.cases) {
  test(entry.name, () => {
    const placed = keyBy(entry.instances, "meshId");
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
