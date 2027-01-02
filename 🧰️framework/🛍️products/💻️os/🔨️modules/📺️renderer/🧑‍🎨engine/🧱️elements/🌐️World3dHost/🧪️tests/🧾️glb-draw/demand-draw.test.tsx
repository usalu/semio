import { cleanup, render } from "@testing-library/react";
import { BufferGeometry, Float32BufferAttribute, Group, Mesh, MeshStandardMaterial, type Object3D } from "three";
import { afterEach, expect, it, vi } from "vitest";
import { GlbInstanceMesh } from "../../🧩️glb-surface/🟦️.tsx";
import { hasWorldGlbDrawV1, recordWorldDraw, readWorldDrawSourceV1, subscribeWorldGlbDrawV1 } from "../../🧱️instance-layers/🧾️draw-receipts/🟦️.ts";
import fixture from "./demand-draw.json" with { type: "json" };

const demand = vi.hoisted(() => ({ frames: 0, asset: undefined as { scene: Object3D } | undefined }));
vi.mock("../../🎨️mesh-render/🟦️.tsx", async importOriginal => {
  const renderer = await importOriginal<typeof import("../../🎨️mesh-render/🟦️.tsx")>();
  const invalidate = () => { demand.frames++; };
  return { ...renderer, useLoader: () => demand.asset, useFrame: () => {}, useThree: (select: (state: { invalidate: () => void }) => unknown) => select({ invalidate }) };
});
afterEach(() => {
  cleanup();
  demand.frames = 0;
  demand.asset = undefined;
});

it("requests a new demand frame when retained GLB correlation arrives after the original draw", async () => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute([0, 0, 0, 1, 0, 0, 0, 1, 0], 3));
  const material = new MeshStandardMaterial();
  const scene = new Group().add(new Mesh(geometry, material));
  demand.asset = { scene };
  const cloned = vi.spyOn(scene, "clone");
  const surface = document.createElement("section");
  const canvas = document.createElement("canvas");
  surface.dataset.meshesJson = "[]";
  document.body.append(surface);
  surface.append(canvas);
  const observe = (revision: string, committed?: string): Object3D["onAfterRender"] => (_renderer, _scene, _camera, drawn) => {
    recordWorldDraw(canvas, surface, revision, true, fixture.instance, fixture.instance, fixture.mesh, drawn.getAttribute("position").count, fixture.source, committed);
  };
  const drawDemand = async () => {
    const requested = demand.frames;
    demand.frames = 0;
    if (requested > 0) {
      expect(requested).toBe(fixture.queuedFramesPerRevision);
      const child = cloned.mock.results[0]!.value.children[0] as Mesh<BufferGeometry, MeshStandardMaterial>;
      child.onAfterRender(undefined as never, undefined as never, undefined as never, child.geometry, child.material, null as never);
    }
    await Promise.resolve();
  };
  const view = (onDraw: Object3D["onAfterRender"]) => <GlbInstanceMesh url={fixture.source} color="#ffffff" emissive="#000000" emissiveIntensity={0} opacity={1} borderColor="#000000" revision="neutral" pickEnabled={false} onDraw={onDraw} />;
  surface.dataset.worldGeometryRevision = fixture.initialRevision;
  const mounted = render(view(observe(fixture.initialRevision)), { container: surface.appendChild(document.createElement("div")) });
  const ready: boolean[] = [];
  const stop = subscribeWorldGlbDrawV1(canvas, () => {
    ready.push(hasWorldGlbDrawV1(canvas, surface, surface.dataset.worldGeometryRevision!));
  });
  try {
    expect(hasWorldGlbDrawV1(canvas, surface, fixture.initialRevision)).toBe(false);
    await drawDemand();
    expect(ready).toEqual([true]);
    expect(readWorldDrawSourceV1(canvas, surface, fixture.initialRevision, fixture.instance, fixture.mesh)?.source).toBe(fixture.source);
    expect(readWorldDrawSourceV1(canvas, surface, fixture.initialRevision, fixture.instance, fixture.mesh, fixture.committedRevision)).toBeUndefined();

    surface.dataset.worldGeometryRevision = fixture.verifiedRevision;
    expect(hasWorldGlbDrawV1(canvas, surface, fixture.verifiedRevision)).toBe(false);
    const verified = observe(fixture.verifiedRevision, fixture.committedRevision);
    mounted.rerender(view(verified));
    expect(cloned).toHaveBeenCalledTimes(1);
    expect(readWorldDrawSourceV1(canvas, surface, fixture.verifiedRevision, fixture.instance, fixture.mesh, fixture.committedRevision)).toBeUndefined();
    await drawDemand();
    expect(readWorldDrawSourceV1(canvas, surface, fixture.verifiedRevision, fixture.instance, fixture.mesh, fixture.committedRevision)?.source).toBe(fixture.source);

    expect(ready).toEqual([true, true]);
    mounted.rerender(view(verified));
    expect(demand.frames).toBe(0);
  } finally {
    stop();
    mounted.unmount();
    surface.remove();
    geometry.dispose();
    material.dispose();
  }
});
