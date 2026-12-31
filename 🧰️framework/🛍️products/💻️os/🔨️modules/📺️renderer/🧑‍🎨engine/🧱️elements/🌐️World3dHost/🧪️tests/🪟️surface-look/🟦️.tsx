/** 🪟️ How element surfaces look in the world 3D view, mounted in a real react-three-fiber root with only the GPU left out: hidden edges, translucent vertex groups, the batched section cap, the cut-away pick filter, hover and selection tint, the selection halo and the shadow flags. Three.js (ray casts, colours, planes) is the oracle. */
import { act, createRoot, extend } from "@react-three/fiber";
import { createElement, type ReactNode } from "react";
import * as three from "three";
import { describe, expect, it, vi } from "vitest";
import fixture from "../🧫️fixtures/🪟️surface-look.json";
import { type MeshStylePalette } from "../../🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts";
import { buildMeshVisuals } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { EngagementPreviewLayer } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import { applyWorldSurfaceTint, worldShadowCastsV1, worldSurfaceTintV1 } from "../../🎨️mesh-render/🪟️surface-look/🟦️.ts";
import { World3dSectionCapStencils, World3dSectionClip, world3dSectionPlane } from "../../📏️modelling/🟦️.tsx";
import { WorldInstanceBatchLayer } from "../../🧱️instance-layers/🧩️instance-batch-layer/🟦️.tsx";
import { partitionWorldInstances } from "../../🧱️instance-layers/🧩️instance-batches/🟦️.ts";
import { WORLD_NO_COMPONENT_IDS, WorldInstanceNode } from "../../🧱️instance-layers/🧊️instance-node/🟦️.tsx";
import { createWorldInstanceChromeStore, WorldInstanceChromeContext } from "../../🧱️instance-layers/🪟️instance-chrome-store/🟦️.ts";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
extend(three as never);

const kinds = { disabled: "#444444", provisional: "#555555", celebrated: "#666666", selected: "#ff0000", highlighted: "#00ff00", hovered: "#0000ff", neutral: "#cccccc" };
const PALETTE = Object.fromEntries(Object.entries(kinds).map(([kind, color]) => [kind, { meshColor: color, lineColor: color, emissiveIntensity: 0, opacity: 1 }])) as unknown as MeshStylePalette;

/** 🔺️ Two triangles facing +z, side by side along x, with one alpha per corner. */
const surfaceData = (alpha: readonly number[]) => ({
  positions: [0, 0, 0, 1, 0, 0, 0, 1, 0, 2, 0, 0, 3, 0, 0, 2, 1, 0],
  normals: [0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1],
  indices: [0, 1, 2, 3, 4, 5],
  colors: alpha.flatMap((a) => [0.5, 0.25, 0.125, a]),
});
const surfaceOf = (id: string) => surfaceData(fixture.surfaces.find((surface) => surface.id === id)!.vertexAlpha);

async function mount(node: ReactNode) {
  const canvas = { style: {}, width: 1, height: 1, addEventListener() {}, removeEventListener() {} } as unknown as HTMLCanvasElement;
  const gl = { render() {}, setSize() {}, setPixelRatio() {}, clearStencil() {}, domElement: canvas, shadowMap: {}, xr: { addEventListener() {}, removeEventListener() {} } };
  const root = createRoot(canvas);
  await root.configure({ gl: gl as never, frameloop: "never", size: { width: 800, height: 600, top: 0, left: 0 } });
  let store!: ReturnType<typeof root.render>;
  await act(async () => {
    store = root.render(node);
  });
  return { root, store, scene: store.getState().scene };
}

function collect<T>(scene: three.Object3D, accept: (object: three.Object3D) => boolean): T[] {
  const found: T[] = [];
  scene.traverse((object) => {
    if (accept(object)) found.push(object as T);
  });
  return found;
}

const solids = (scene: three.Object3D) => collect<three.Mesh>(scene, (object) => object.userData.world3dSolid === true);
const lines = (scene: three.Object3D) => collect<three.LineSegments>(scene, (object) => (object as three.LineSegments).isLineSegments === true);
const halos = (scene: three.Object3D) => lines(scene).filter((line) => line.userData.world3dSelectionHalo === true && line.visible);
const outlines = (scene: three.Object3D) => lines(scene).filter((line) => line.userData.world3dSelectionHalo !== true);
const materialsOf = (mesh: three.Mesh) => [mesh.material].flat() as three.MeshStandardMaterial[];

/** 🧩️ The shader a material compiles to, from three's own standard shader. */
function compiled(material: three.Material) {
  const shader = { uniforms: {} as Record<string, { value: unknown }>, vertexShader: three.ShaderLib.standard.vertexShader, fragmentShader: three.ShaderLib.standard.fragmentShader };
  material.onBeforeCompile(shader as never, null as never);
  return shader;
}

async function mountNode(alpha: string, selected: boolean, hovered = false, shading?: string) {
  const data = surfaceOf(alpha);
  const record = { id: "element", data };
  const visuals = buildMeshVisuals(record);
  const chrome = createWorldInstanceChromeStore();
  chrome.setSnapshot({ selectedIds: new Set(selected ? ["element"] : []), hoveredId: hovered ? "element" : null, hoveredIds: null, hoveredKindId: null, previewInstanceIds: null });
  const node = createElement(WorldInstanceNode, {
    instance: { id: "element" },
    index: 0,
    meshRecord: record,
    meshData: data,
    geometry: visuals.geometry!,
    borderGeometry: visuals.border!,
    palette: PALETTE,
    vertexPick: null,
    edgeGeometry: null,
    position: [0, 0, 0],
    scale: [1, 1, 1],
    targets: { mesh: true, face: false, edge: false, vertex: false },
    selectionMode: "mesh",
    selectedComponentIds: WORLD_NO_COMPONENT_IDS,
    previewComponentIds: WORLD_NO_COMPONENT_IDS,
    showEdges: true,
    shading,
    pickEnabled: true,
    paintFromHit: () => {},
    onPaintHover: () => {},
    onInstancePointerDown: () => {},
    onInstancePointerMove: () => {},
    onWorldPick: () => {},
    onComponentHover: () => {},
    mergeMode: () => "replace",
    subElementPaint: {} as never,
  });
  return { ...(await mount(createElement(WorldInstanceChromeContext.Provider, { value: chrome }, node))), chrome };
}

async function mountBatch(alpha: string, count: number, advance = true) {
  const data = surfaceOf(alpha);
  const chrome = createWorldInstanceChromeStore();
  const meshVisuals = new Map([["element", buildMeshVisuals({ id: "element", data })]]);
  const meshDataById = new Map([["element", data]]);
  const renderBatch = (offset: number) => {
    const instances = Array.from({ length: count }, (_unused, index) => ({ id: `slot:${index}`, meshId: "element", position: [offset, index * 4, 0] as const }));
    const { batches } = partitionWorldInstances(instances, () => false, 0);
    return createElement(WorldInstanceBatchLayer, {
      batches,
      instances,
      meshVisuals,
      meshDataById,
      palette: PALETTE,
      chrome,
      targets: { mesh: true, face: false, edge: false, vertex: false } as never,
      pickEnabled: true,
      showEdges: true,
      onInstancePointerDown: () => {},
      onInstancePointerMove: () => {},
      onWorldPick: () => {},
      onComponentHover: () => {},
      mergeMode: () => "replace",
    });
  };
  const mounted = await mount(renderBatch(0));
  if (advance) await act(async () => mounted.store.getState().advance(16));
  return { ...mounted, chrome, renderBatch };
}

const chromeOf = (selected: readonly string[], hovered: string | null = null) => ({ selectedIds: new Set(selected), previewInstanceIds: null, hoveredId: hovered, hoveredIds: null, hoveredKindId: null });

it("picks only draw slots published by the current progressive fill", async () => {
  const mounted = await mountBatch("opaque", 300, false);
  const mesh = solids(mounted.scene)[0] as three.InstancedMesh;
  const raycaster = new three.Raycaster(new three.Vector3(), new three.Vector3(0, 0, -1));
  const picks = (x: number, slot: number) => {
    raycaster.ray.origin.set(x + 0.2, slot * 4 + 0.2, 1);
    return raycaster.intersectObject(mesh).map((hit) => hit.instanceId);
  };
  let clock = 0;
  const time = vi.spyOn(performance, "now").mockImplementation(() => clock += 2);
  try {
    expect(mesh.count).toBe(0);
    await act(async () => mounted.store.getState().advance(16));
    expect(mesh.count).toBe(128);
    expect(picks(0, 127)).toEqual([127]);
    expect(picks(0, 128)).toEqual([]);
    await act(async () => mounted.store.getState().advance(32));
    expect(mesh.count).toBe(256);
    expect(picks(0, 128)).toEqual([128]);

    await act(async () => void mounted.root.render(mounted.renderBatch(10)));
    expect(solids(mounted.scene)[0]).toBe(mesh);
    expect(mesh.count).toBe(0);
    expect(picks(0, 127)).toEqual([]);
    await act(async () => mounted.store.getState().advance(48));
    expect(picks(10, 127)).toEqual([127]);
    expect(picks(0, 127)).toEqual([]);
    expect(picks(10, 128)).toEqual([]);
  } finally {
    time.mockRestore();
    await act(async () => mounted.root.unmount());
  }
});

describe("🪟️ translucent vertex colours", () => {
  it.each(fixture.surfaces)("splits $id into opaque and blended draw groups", ({ vertexAlpha, groups, castsShadow }) => {
    const geometry = buildMeshVisuals({ id: "surface", data: surfaceData(vertexAlpha) }).geometry!;
    expect(geometry.groups.map((group) => [group.start, group.count, group.materialIndex])).toEqual(groups);
    expect(worldShadowCastsV1(geometry)).toBe(castsShadow);
    const mesh = new three.Mesh(geometry, groups.length ? [new three.MeshBasicMaterial(), new three.MeshBasicMaterial()] : new three.MeshBasicMaterial());
    const ray = new three.Raycaster(new three.Vector3(), new three.Vector3(0, 0, -1));
    for (const triangle of [0, 1]) {
      ray.ray.origin.set(triangle * 2 + 0.2, 0.2, 1);
      const [hit] = ray.intersectObject(mesh);
      expect(hit!.faceIndex).toBe(triangle);
      const blended = vertexAlpha.slice(triangle * 3, triangle * 3 + 3).some((alpha) => alpha < 1);
      if (groups.length) expect(hit!.face!.materialIndex).toBe(blended ? 1 : 0);
    }
  });

  it("draws the translucent group blended without writing depth, in the per-element and the batched path", async () => {
    for (const mounted of [await mountNode("pane-in-frame", false), await mountBatch("pane-in-frame", 2)]) {
      const [opaque, blended] = materialsOf(solids(mounted.scene)[0]!);
      expect([opaque!.transparent, opaque!.depthWrite, opaque!.vertexColors]).toEqual([false, true, true]);
      expect([blended!.transparent, blended!.depthWrite, blended!.vertexColors]).toEqual([true, false, true]);
      await act(async () => mounted.root.unmount());
    }
  });
});

describe("✏️ edges behind surfaces", () => {
  it("depth tests every outline, offsets the surfaces behind their edges and draws outlines unscaled, in both paths", async () => {
    for (const mounted of [await mountNode("opaque", false), await mountBatch("opaque", 2)]) {
      for (const line of outlines(mounted.scene)) {
        expect((line.material as three.LineBasicMaterial).depthTest).toBe(true);
        expect(line.scale.toArray()).toEqual([1, 1, 1]);
      }
      expect(outlines(mounted.scene)).toHaveLength(1);
      for (const material of materialsOf(solids(mounted.scene)[0]!)) expect([material.polygonOffset, material.polygonOffsetFactor > 0, material.polygonOffsetUnits > 0]).toEqual([true, true, true]);
      expect(halos(mounted.scene)).toHaveLength(0);
      await act(async () => mounted.root.unmount());
    }
  });
});

describe("🎯️ hover and selection", () => {
  it.each(fixture.tints)("tints $kind (heatmap $heatmap) by $share over the material colour", ({ kind, heatmap, from, share }) => {
    const tint = worldSurfaceTintV1(kind as never, PALETTE, heatmap);
    expect(tint[3]).toBeCloseTo(share, 6);
    if (share > 0) expect(tint.slice(0, 3)).toEqual(new three.Color(PALETTE[from as keyof typeof PALETTE].meshColor).toArray());
  });

  it.each(fixture.tints.filter((row) => row.share > 0))("leaves an authored material judgeable: $kind tints less than a third as strongly", ({ kind, heatmap, share }) => {
    expect(worldSurfaceTintV1(kind as never, PALETTE, heatmap, true)[3]).toBeCloseTo(share * 0.3, 6);
  });

  it("mixes the tint into three's standard shader over the vertex colour", () => {
    for (const source of ["uniform", "instance"] as const) {
      const material = new three.MeshStandardMaterial({ vertexColors: true });
      applyWorldSurfaceTint(material, source);
      const shader = compiled(material);
      const tint = source === "uniform" ? "world3dTint" : "vWorld3dTint";
      expect(shader.fragmentShader.indexOf(`mix( diffuseColor.rgb, ${tint}.rgb, ${tint}.a )`)).toBeGreaterThan(shader.fragmentShader.indexOf("#include <color_fragment>"));
      expect(shader.vertexShader.includes("vWorld3dTint = world3dTint;")).toBe(source === "instance");
      expect(material.customProgramCacheKey()).toContain(source);
    }
  });

  it("keeps the material colour and applies the same tint in the per-element and the batched path", async () => {
    const node = await mountNode("opaque", true);
    const [material] = materialsOf(solids(node.scene)[0]!);
    expect(material!.color.getHexString()).toBe("ffffff");
    expect(material!.vertexColors).toBe(true);
    expect(compiled(material!).uniforms.world3dTint!.value).toEqual(worldSurfaceTintV1("selected", PALETTE, false));

    const batch = await mountBatch("opaque", 2);
    const mesh = solids(batch.scene)[0]! as three.InstancedMesh;
    const read = (slot: number) => Array.from((mesh.geometry.getAttribute("world3dTint").array as Float32Array).slice(slot * 4, slot * 4 + 4));
    const expected = (kind: "selected" | "hovered" | "neutral") => Array.from(Float32Array.from(worldSurfaceTintV1(kind, PALETTE, false)));
    expect(read(0)).toEqual(expected("neutral"));
    await act(async () => batch.chrome.setSnapshot(chromeOf(["slot:0"], "slot:1")));
    expect(read(0)).toEqual(expected("selected"));
    expect(read(1)).toEqual(expected("hovered"));
    expect(materialsOf(mesh)[0]!.color.getHexString()).toBe("ffffff");
    await act(async () => batch.chrome.setSnapshot(chromeOf([])));
    expect(read(0)).toEqual(expected("neutral"));
    await act(async () => node.root.unmount());
    await act(async () => batch.root.unmount());
  });

  it("draws a selected element's outline through whatever hides it, and only the selected one", async () => {
    const node = await mountNode("opaque", true);
    const [halo] = halos(node.scene);
    expect((halo!.material as three.LineBasicMaterial).depthTest).toBe(false);
    expect(new three.Color((halo!.material as three.LineBasicMaterial).color).getHexString()).toBe("ff0000");
    await act(async () => node.root.unmount());

    const batch = await mountBatch("opaque", 3);
    await act(async () => batch.chrome.setSnapshot(chromeOf(["slot:2"])));
    const [selected] = halos(batch.scene);
    expect((selected!.material as three.LineBasicMaterial).depthTest).toBe(false);
    const positions = selected!.geometry.getAttribute("position").array as Float32Array;
    const count = selected!.geometry.drawRange.count;
    expect(count).toBe(outlines(batch.scene)[0]!.geometry.drawRange.count / 3);
    for (let vertex = 0; vertex < count; vertex += 1) expect(positions[vertex * 3 + 1]).toBeGreaterThanOrEqual(8);
    await act(async () => batch.chrome.setSnapshot(chromeOf([])));
    expect(halos(batch.scene)).toHaveLength(0);
    await act(async () => batch.root.unmount());
  });
});

describe("🌑️ shadow flags", () => {
  it("lets element meshes cast and receive shadows, translucent panes only receive them", async () => {
    for (const [alpha, casts] of [["opaque", true], ["pane", false]] as const) {
      for (const mounted of [await mountNode(alpha, false), await mountBatch(alpha, 2)]) {
        const [mesh] = solids(mounted.scene);
        expect([mesh!.castShadow, mesh!.receiveShadow]).toEqual([casts, true]);
        for (const line of lines(mounted.scene)) expect(line.castShadow).toBe(false);
        await act(async () => mounted.root.unmount());
      }
    }
  });

  it("leaves the translucent group of a mixed mesh out of the shadow map", async () => {
    const mounted = await mountNode("pane-in-frame", false);
    const [mesh] = solids(mounted.scene);
    const depth = new three.MeshDepthMaterial();
    expect(mesh!.geometry.groups.map((group) => group.materialIndex)).toEqual([0, 1]);
    for (const group of mesh!.geometry.groups) {
      mesh!.onBeforeShadow(null as never, null as never, null as never, null as never, mesh!.geometry, depth, group as never);
      expect(depth.depthWrite).toBe(group.materialIndex === 0);
      mesh!.onAfterShadow(null as never, null as never, null as never, null as never, mesh!.geometry, depth, group as never);
      expect(depth.depthWrite).toBe(true);
    }
    await act(async () => mounted.root.unmount());
  });
});

describe("✂️ section cut", () => {
  const section = { normal: fixture.section.normal, origin: fixture.section.origin, cap: true } as never;

  it("carries distinct authored cap colors into the unlit stencil material", async () => {
    for (const color of ["#E02040", "#12aBcF"]) {
      const section = { normal: [0, 0, 1], origin: [0, 0, 0], cap: { tone: "secondary", color } } as const;
      const mounted = await mount(createElement(World3dSectionClip, { section, groupRef: { current: null }, capHex: color, outlineHex: "#000000", extent: 10 }));
      const [cap] = collect<three.Mesh>(mounted.scene, (object) => object.userData.world3dSectionCap === true);
      expect(cap).toBeDefined();
      const material = cap!.material as three.MeshBasicMaterial;
      expect(material.isMeshBasicMaterial).toBe(true);
      expect(material.stencilWrite).toBe(true);
      expect(new three.Color(material.color).getHexString(three.SRGBColorSpace)).toBe(color.slice(1).toLowerCase());
      await act(async () => mounted.root.unmount());
    }
  });

  it("caps batched solids with stencil passes that share their instances", async () => {
    const batch = await mountBatch("opaque", 3);
    const group = batch.scene;
    const [solid] = solids(group) as three.InstancedMesh[];
    expect(solid!.isInstancedMesh).toBe(true);
    const stencils = new World3dSectionCapStencils(world3dSectionPlane(section));
    stencils.sync(group);
    const passes = solid!.children as three.InstancedMesh[];
    expect(passes).toHaveLength(2);
    for (const pass of passes) {
      expect(pass.isInstancedMesh).toBe(true);
      expect(pass.instanceMatrix).toBe(solid!.instanceMatrix);
      expect(pass.count).toBe(3);
    }
    group.updateMatrixWorld(true);
    const ray = new three.Raycaster(new three.Vector3(0.2, 8.2, 1), new three.Vector3(0, 0, -1));
    expect(ray.intersectObjects(passes, false)).toHaveLength(0);
    solid!.count = 2;
    passes[0]!.onBeforeRender(null as never, null as never, null as never, null as never, null as never, null as never);
    expect(passes[0]!.count).toBe(2);
    stencils.dispose();
    expect(solid!.children).toHaveLength(0);
    await act(async () => batch.root.unmount());
  });

  it("removes hits on the cut-away side from hover and picking, and restores the filter afterwards", async () => {
    const group = { current: null as three.Group | null };
    const scene = (shown: boolean) => createElement(
      "group",
      null,
      createElement("group", { ref: group, userData: { world3dInstanceRoot: true } }, createElement("mesh", { name: "element" })),
      createElement("mesh", { name: "furniture" }),
      shown ? createElement(World3dSectionClip, { section, groupRef: group, outlineHex: "#cccccc", extent: 10 }) : null,
    );
    const mounted = await mount(scene(true));
    const plane = world3dSectionPlane(section);
    const element = group.current!.children[0]!;
    const furniture = mounted.scene.getObjectByName("furniture")!;
    const hits = fixture.section.points.flatMap((point) => [element, furniture].map((object) => ({ object, point: new three.Vector3(point.at[0], point.at[1], point.at[2]) })));
    const filtered = mounted.store.getState().events.filter!(hits as never, mounted.store.getState()) as unknown as typeof hits;
    for (const point of fixture.section.points) {
      const at = new three.Vector3(point.at[0], point.at[1], point.at[2]);
      expect(plane.distanceToPoint(at) < 0, JSON.stringify(point.at)).toBe(point.cutAway);
      expect(filtered.some((hit) => hit.object === element && hit.point.equals(at))).toBe(!point.cutAway);
      expect(filtered.some((hit) => hit.object === furniture && hit.point.equals(at))).toBe(true);
    }
    await act(async () => void mounted.root.render(scene(false)));
    expect(mounted.store.getState().events.filter).toBeUndefined();
    await act(async () => mounted.root.unmount());
  });
});

describe("📐️ tool previews", () => {
  it("reuses the shared segment without disposing it when a preview moves or disappears", async () => {
    const preview = (to: number) => createElement(EngagementPreviewLayer, { items: to ? [{ kind: "segment", from: [0, 0, 0], to: [to, 0, 0] } as never] : [], color: "#ff0000", toneHex: () => "#ff0000" });
    const mounted = await mount(preview(1));
    const geometry = lines(mounted.scene)[0]!.geometry;
    const released = vi.fn();
    geometry.addEventListener("dispose", released);
    try {
      for (const length of [1, 2]) {
        await act(async () => void mounted.root.render(preview(length)));
        const line = lines(mounted.scene)[0]!;
        expect(line.geometry).toBe(geometry);
        expect(line.scale.toArray()).toEqual([length, 0, 0]);
      }
      await act(async () => void mounted.root.render(preview(0)));
      expect(lines(mounted.scene)).toHaveLength(0);
      expect(released).not.toHaveBeenCalled();
    } finally {
      geometry.removeEventListener("dispose", released);
    }
    await act(async () => mounted.root.unmount());
  });
});
