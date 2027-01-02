/** 🧪️ Mounts the actual World verification hook with a cancellable renderer owner. */
import { expect, test } from "vitest";
import { renderHook, waitFor } from "@testing-library/react";
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { useWorldLaneVerificationV1 } from "./world-verification.ts";
import { worldWithCommittedLaneRevisionV1 } from "../🚚️surface-scene-lanes/world-committed.ts";

test("mounted verification detaches immediately on replacement, owner change and unmount", async () => {
  const mesh = "a😀".repeat(9000), instances = "[]";
  const texts = new Map([["framework.scene.world3d.meshes", mesh], ["framework.scene.world3d.instances", instances]]);
  const spine = { committedRevision: "ab".repeat(32), lanes: [
    { lane: "meshes", bytes: new TextEncoder().encode(mesh).length, hash: windowResourceTextDigest([mesh]) },
    { lane: "instances", bytes: 2, hash: windowResourceTextDigest([instances]) },
  ] };
  const owner = { store: {}, id: 1, key: "world", schema: "world-3d@1" };
  const hook = renderHook(({ source, lanes, activeOwner }) => useWorldLaneVerificationV1(source, lanes, activeOwner), { initialProps: { source: spine as Record<string, unknown> | undefined, lanes: texts as ReadonlyMap<string, string> | undefined, activeOwner: owner } });
  expect(hook.result.current).toBeUndefined();
  await waitFor(() => expect(hook.result.current?.matches(spine, texts)).toBe(true), { timeout: 3000 });
  const scene = { committedRevision: spine.committedRevision, meshesJson: mesh, instancesJson: instances };
  expect(worldWithCommittedLaneRevisionV1(scene, spine, texts, hook.result.current).committedRevision).toBe(spine.committedRevision);
  const changed = new Map(texts); changed.set("framework.scene.world3d.instances", "{}");
  hook.rerender({ source: spine, lanes: changed, activeOwner: owner });
  expect(hook.result.current).toBeUndefined();
  expect(worldWithCommittedLaneRevisionV1(scene, spine, changed, hook.result.current).committedRevision).toBeUndefined();
  hook.rerender({ source: spine, lanes: texts, activeOwner: { ...owner, store: {} } });
  expect(hook.result.current).toBeUndefined();
  hook.rerender({ source: undefined, lanes: undefined, activeOwner: owner });
  expect(hook.result.current).toBeUndefined();
  hook.unmount();
});
