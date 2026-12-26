// @vitest-environment jsdom
/** 🧊️ Tests CAD mesh identity, preview cancellation and progressive display. */
import { expect, it } from "vitest";
import { emptyMeshTransfer, solidRef } from "@semio-tech/cad-engine-ts/registry";
import type { MeshTransfer } from "@semio-tech/cad-engine-ts/registry";
import type { SolidRef } from "@semio-tech/s-spatial-kernel-ts/geometry";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { act, renderHook, waitFor } from "@testing-library/react";
import { THREE } from "../../🔌️ports/🟦️.ts";
import { buildBufferGeometryFromMeshTransfer, meshTransferIdentityKey, useDocumentMeshes } from "../../🧲️geometry-targets/🧊️mesh-transfers/🟦️.ts";
import meshIdentity from "./🧊️mesh-identity.json";
import meshProgress from "./🧊️mesh-progress.json";

it("renders distinct meshes whose sampled position coordinates would share a cache key", () => {
  const pool = new Map<string, ReturnType<typeof buildBufferGeometryFromMeshTransfer>>();
  try {
    for (const [i, points] of meshIdentity.positions.entries()) {
      const mesh = {
        ...emptyMeshTransfer(),
        position: new Float32Array(points.flat()),
        normal: new Float32Array([0, 0, 1, 0, 0, 1, 0, 0, 1]),
        index: new Uint32Array([0, 1, 2]),
      };
      const key = meshTransferIdentityKey(mesh);
      expect(meshTransferIdentityKey(mesh)).toBe(key);
      const geometry = pool.get(key) ?? buildBufferGeometryFromMeshTransfer(mesh);
      pool.set(key, geometry);
      geometry.computeBoundingBox();
      const oracle = new THREE.Box3().setFromPoints(points.map(([x, y, z]) => new THREE.Vector3(x, y, z)));
      expect(oracle.max.toArray()).toEqual(meshIdentity.maximums[i]);
      expect(geometry.boundingBox?.max.toArray()).toEqual(oracle.max.toArray());
    }
  } finally {
    for (const geometry of pool.values()) geometry.dispose();
  }
});
it("skips obsolete meshes and shows the latest meshes as they arrive", async () => {
  const makeModel = (ids: readonly string[]) => {
    const model = new Model();
    for (const id of ids) model.solids[id] = { id: solidRef(id), shellIds: [] };
    return model;
  };
  const calls: string[] = [];
  const jobs = new Map<string, (mesh: MeshTransfer) => void>();
  const kernel = {
    tessellate(solid: SolidRef) {
      const id = String(solid);
      calls.push(id);
      return new Promise<MeshTransfer>((resolve) => jobs.set(id, resolve));
    },
  };
  const mesh: MeshTransfer = {
    ...emptyMeshTransfer(),
    position: new Float32Array(meshIdentity.positions[0]!.flat()),
    normal: new Float32Array([0, 0, 1, 0, 0, 1, 0, 0, 1]),
    index: new Uint32Array([0, 1, 2]),
  };
  const view = renderHook(({ model }) => useDocumentMeshes(kernel, model, 0.02), { initialProps: { model: makeModel(meshProgress.initial) } });
  try {
    await waitFor(() => expect(calls).toEqual(meshProgress.expectedCalls.slice(0, 1)));
    view.rerender({ model: makeModel(meshProgress.superseded) });
    view.rerender({ model: makeModel(meshProgress.latest) });
    await act(async () => jobs.get(meshProgress.initial[0]!)!(mesh));
    await waitFor(() => expect(calls).toEqual(meshProgress.expectedCalls.slice(0, 2)));
    expect(view.result.current).toHaveLength(0);
    await act(async () => jobs.get(meshProgress.latest[0]!)!(mesh));
    await waitFor(() => {
      expect(calls).toEqual(meshProgress.expectedCalls);
      expect(view.result.current.map(({ solid }) => String(solid))).toEqual(meshProgress.latest.slice(0, 1));
    });
    await act(async () => jobs.get(meshProgress.latest[1]!)!(mesh));
    await waitFor(() => expect(view.result.current.map(({ solid }) => String(solid))).toEqual(meshProgress.latest));
  } finally {
    view.unmount();
    await act(async () => { for (const resolve of jobs.values()) resolve(mesh); });
  }
});
