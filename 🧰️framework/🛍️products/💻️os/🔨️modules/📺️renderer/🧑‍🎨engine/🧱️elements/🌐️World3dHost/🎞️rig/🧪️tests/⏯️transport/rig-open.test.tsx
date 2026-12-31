import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { UiI18nProvider, createShellI18nInstance, disposeShellI18nInstance } from "@semio-tech/ui-react/source";
import { Group, Matrix4, Mesh, MeshBasicMaterial, PerspectiveCamera, Scene, type Skeleton, Vector3 } from "three";
import { afterEach, expect, it, vi } from "vitest";
import { WorldRig } from "../../🟦️.tsx";
import { useRigReading } from "../../📖️reading/🟦️.ts";
import { geometryFromMesh } from "../../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { base64, laneOf } from "../🧰️build.ts";
import stageRetain from "./rig-stage-retain.json";
import fixture from "./rig-open.json";
import cameraListChange from "../../🧫️fixtures/camera-list-change.json";
import clipListChange from "../../🧫️fixtures/clip-list-change.json";
import skin from "../🎭️stage/skin-influences.json";
import shortened from "./skin-shortened.json";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const rigJson = (variant: typeof fixture.before) => {
  const lane = laneOf({
    nodes: [{ parent: -1, translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], weights: [] }],
    clips: [{
      id: fixture.clipId, name: variant.name,
      channels: [{ node: 0, path: "translation", interpolation: "LINEAR", times: [0, variant.duration], values: [0, 0, 0, 1, 0, 0] }],
    }],
  });
  lane.cameras = [{ node: 0, id: fixture.cameraId, name: variant.camera, type: "perspective", yfov: 0.6, znear: 0.1, zfar: 200 }];
  return JSON.stringify(lane);
};

it.each([
  { name: "opening a different file", opened: fixture.after },
  { name: "reopening the same file", opened: fixture.updated },
])("$name retires the previous playback and file camera", ({ opened }) => {
  let nextFrame = 0;
  vi.stubGlobal("requestAnimationFrame", vi.fn(() => ++nextFrame));
  vi.stubGlobal("cancelAnimationFrame", vi.fn());
  const locale = createShellI18nInstance("en");
  const scene = new Scene();
  const camera = new PerspectiveCamera(50, 1, 0.2, 1000);
  camera.position.set(1, 2, 3);
  const controls = { enabled: true };
  const group = Object.assign(new Group(), { __r3f: { root: { getState: () => ({ scene, camera, controls, size: { width: 800, height: 600 }, invalidate: () => {} }) } } });
  scene.add(group);
  const hostRef = { current: document.createElement("div") };
  const groupRef = { current: group };
  const keyBound = () => false;
  function RigWindow({ owner, payload }: { owner: string; payload: string }) {
    const reading = useRigReading(payload);
    return (
      <UiI18nProvider instance={locale}>
        <WorldRig owner={owner} keyBound={keyBound} drawable reading={reading} hostRef={hostRef} groupRef={groupRef} locale="en" />
      </UiI18nProvider>
    );
  }
  const setup = (owner: string, value: typeof fixture.before) => <RigWindow owner={owner} payload={rigJson(value)} />;

  try {
    const view = render(setup("open-1", fixture.before));
    const time = () => Number(view.getByRole("slider", { name: "Time" }).getAttribute("aria-valuenow"));
    const trigger = () => view.getByRole("combobox", { name: "Camera" });
    act(() => {
      const slider = view.getByRole("slider", { name: "Time" });
      fireEvent.keyDown(slider, { key: "End" });
      fireEvent.keyUp(slider, { key: "End" });
    });
    fireEvent.click(view.getByRole("button", { name: "Previous frame" }));
    expect(time()).toBeCloseTo(fixture.seek);
    fireEvent.keyDown(trigger(), { key: "ArrowDown" });
    fireEvent.click(view.getByRole("option", { name: fixture.before.camera }));
    act(() => { fireEvent.click(view.getByRole("button", { name: "Play (Space)" })); });
    expect(view.getByRole("button", { name: "Pause (Space)" })).toBeDefined();
    expect(trigger().textContent).toBe(fixture.before.camera);
    (scene.onBeforeRender as () => void)();
    expect(controls.enabled).toBe(false);

    view.rerender(setup("open-1", fixture.updated));
    expect(time()).toBeCloseTo(fixture.seek);
    expect(view.getByRole("button", { name: "Pause (Space)" })).toBeDefined();
    expect(trigger().textContent).toBe(fixture.updated.camera);

    view.rerender(setup("open-2", opened));
    expect(time()).toBe(0);
    expect(view.getByRole("button", { name: "Play (Space)" })).toBeDefined();
    expect(trigger().textContent).toBe("Free view");
    expect(camera.position.toArray()).toEqual([1, 2, 3]);
    expect(controls.enabled).toBe(true);
  } finally { disposeShellI18nInstance(locale); }
});

it.each([
  { language: "en", notice: "The graphics device cannot animate every skin in this view. You can still edit and export the model." },
  { language: "de", notice: "Das Grafikgerät kann nicht alle Skins in dieser Ansicht animieren. Sie können das Modell weiterhin bearbeiten und exportieren." },
] as const)("keeps other geometry active and reports a device skin limit in $language", async ({ language, notice }) => {
  const ui = createShellI18nInstance(language);
  const scene = new Scene();
  const camera = new PerspectiveCamera();
  const group = Object.assign(new Group(), { __r3f: { root: { getState: () => ({
    scene, camera, controls: null, size: { width: 800, height: 600 }, invalidate: () => {}, gl: { capabilities: { maxTextureSize: 4 } },
  }) } } });
  const root = new Group();
  root.userData.world3dInstanceId = "node-0-0";
  const repeat = (values: number[]) => Array.from({ length: 3 }, () => values).flat();
  const surface = { positions: skin.positions, normals: [], indices: skin.indices };
  const failed = new Mesh(geometryFromMesh({ ...surface, joints: repeat(skin.joints), weights: repeat(skin.weights) }));
  const supported = new Mesh(geometryFromMesh({ ...surface, joints: repeat([4, 0, 0, 0]), weights: repeat([1, 0, 0, 0]) }));
  root.add(failed, supported);
  group.add(root);
  scene.add(group);

  const nodes = skin.translations.map(x => ({ parent: -1, translation: [x, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], weights: [] }));
  const identity = new Matrix4().elements;
  const lane = laneOf({ nodes, clips: [] });
  lane.frame = identity;
  lane.skins = [{ joints: skin.translations.map((_, slot) => slot), inverseBind: { f32: base64(nodes.flatMap(() => identity)) } }];
  lane.bindings = [{ instance: "node-0-0", node: 0, skin: 0 }];
  const payload = JSON.stringify(lane);
  function Window() {
    return <UiI18nProvider instance={ui}>
      <WorldRig drawable keyBound={() => false} reading={useRigReading(payload)} hostRef={{ current: null }} groupRef={{ current: group }} locale={language} />
    </UiI18nProvider>;
  }
  const view = render(<Window />);
  const draw = () => {
    scene.updateMatrixWorld(true);
    (scene.onBeforeRender as () => void)();
  };

  try {
    await act(async () => draw());
    expect(view.getByRole("status").textContent).toBe(notice);
    expect(failed.visible).toBe(true);
    expect(failed.getVertexPosition(0, new Vector3()).toArray()).toEqual([0, 0, 0]);
    expect(supported.getVertexPosition(0, new Vector3()).toArray()).toEqual([4, 0, 0]);
    root.remove(failed);
    await act(async () => draw());
    expect(view.queryByRole("status")).toBeNull();
    expect(supported.getVertexPosition(0, new Vector3()).x).toBe(4);
  } finally {
    view.unmount();
    disposeShellI18nInstance(ui);
    for (const mesh of [failed, supported]) {
      mesh.material.dispose();
      mesh.geometry.dispose();
    }
  }
});

it("keeps the drawn pose of a reindexed clip until that clip is deleted", () => {
  const ui = createShellI18nInstance("en");
  const scene = new Scene();
  const camera = new PerspectiveCamera();
  const group = Object.assign(new Group(), { __r3f: { root: { getState: () => ({
    scene, camera, controls: null, size: { width: 800, height: 600 }, invalidate: () => {},
  }) } } });
  const instance = new Group();
  instance.userData.world3dInstanceId = "node-0-0";
  instance.userData.world3dMatrix = new Matrix4().toArray();
  group.add(instance);
  scene.add(group);

  const { tracks, duration } = clipListChange;
  const input = (keys: (keyof typeof tracks)[]) => JSON.stringify(laneOf({
    nodes: [{ parent: -1, translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], weights: [] }],
    clips: keys.map((key, index) => ({
      id: `animation-${index}`, name: tracks[key].name,
      channels: [{ node: 0, path: "translation", interpolation: "LINEAR", times: [0, duration], values: tracks[key].values }],
    })),
  }));
  function Window({ payload }: { payload: string }) {
    return <UiI18nProvider instance={ui}>
      <WorldRig owner="model" drawable keyBound={() => false} reading={useRigReading(payload)} hostRef={{ current: null }} groupRef={{ current: group }} locale="en" />
    </UiI18nProvider>;
  }
  const view = render(<Window payload={input(["lead", "active", "next"])} />);
  const trigger = () => view.getByRole("combobox", { name: "Animation clip" });
  const slider = () => view.getByRole("slider", { name: "Time" });
  const draw = () => (scene.onBeforeRender as () => void)();

  try {
    fireEvent.keyDown(trigger(), { key: "ArrowDown" });
    fireEvent.click(view.getByRole("option", { name: tracks.next.name }));
    act(() => {
      fireEvent.keyDown(slider(), { key: "End" });
      fireEvent.keyUp(slider(), { key: "End" });
    });
    draw();
    expect(instance.position.x).toBe(tracks.next.values[3]);
    view.rerender(<Window payload={input(["active", "next"])} />);
    draw();
    expect(trigger().textContent).toBe(tracks.next.name);
    expect(Number(slider().getAttribute("aria-valuenow"))).toBe(duration);
    expect(instance.position.x).toBe(tracks.next.values[3]);
    view.rerender(<Window payload={input(["active"])} />);
    draw();
    expect(trigger().textContent).toBe(tracks.active.name);
    expect(Number(slider().getAttribute("aria-valuenow"))).toBe(0);
    expect(instance.position.x).toBe(0);
  } finally { disposeShellI18nInstance(ui); }
});

it.each(cameraListChange.cases)("retains the right view when $name", (scenario) => {
  const ui = createShellI18nInstance("en");
  const scene = new Scene();
  const camera = new PerspectiveCamera(50, 1, 0.1, 1000);
  camera.position.fromArray(cameraListChange.free);
  const controls = { enabled: true };
  const group = Object.assign(new Group(), { __r3f: { root: { getState: () => ({
    scene, camera, controls, size: { width: 800, height: 600 }, invalidate: () => {},
  }) } } });
  scene.add(group);

  function Window({ keys }: { keys: string[] }) {
    const nodes = keys.map(key => cameraListChange.nodes[key as keyof typeof cameraListChange.nodes]);
    const reading = useRigReading(JSON.stringify({
      frame: new Matrix4().toArray(),
      nodes: nodes.map(node => ({ parent: "parent" in node ? keys.indexOf(node.parent) : -1, translation: [node.x, 0, 0] })),
      cameras: nodes.flatMap((node, at) => "camera" in node ? [{
        id: "stable" in scenario && scenario.stable
          ? `camera-lineage-${Object.keys(cameraListChange.nodes).indexOf(keys[at]!)}`
          : `camera-node-${at}`,
        node: at, name: node.camera, ...cameraListChange.projection,
      }] : []),
    }));
    return <UiI18nProvider instance={ui}>
      <WorldRig owner="model" drawable keyBound={() => false} reading={reading} hostRef={{ current: null }} groupRef={{ current: group }} locale="en" />
    </UiI18nProvider>;
  }
  const view = render(<Window keys={scenario.before} />);
  const trigger = () => view.getByRole("combobox", { name: "Camera" });
  const draw = () => (scene.onBeforeRender as () => void)();

  try {
    fireEvent.keyDown(trigger(), { key: "ArrowDown" });
    fireEvent.click(view.getByRole("option", { name: scenario.selected }));
    draw();
    expect(camera.position.toArray()).toEqual([3, 0, 0]);
    view.rerender(<Window keys={scenario.after} />);
    draw();
    expect(trigger().textContent).toBe(scenario.expected);
    if ("node" in scenario && scenario.node !== undefined) {
      const authored = cameraListChange.projection;
      const expected = new PerspectiveCamera(authored.yfov * 180 / Math.PI, 800 / 600, authored.znear, authored.zfar);
      const objects = new Map(scenario.after.map(key => {
        const node = cameraListChange.nodes[key as keyof typeof cameraListChange.nodes];
        const object = key === scenario.node ? expected : new Group();
        object.position.x = node.x;
        return [key, object] as const;
      }));
      for (const [key, object] of objects) {
        const node = cameraListChange.nodes[key as keyof typeof cameraListChange.nodes];
        if ("parent" in node) objects.get(node.parent)!.add(object);
      }
      expected.updateWorldMatrix(true, false);
      expect(expected.matrixWorld.elements[12]).toBe(scenario.x);
      expect(camera.position.toArray()).toEqual(expected.matrixWorld.elements.slice(12, 15));
      camera.projectionMatrix.elements.forEach((value, at) => expect(value).toBeCloseTo(expected.projectionMatrix.elements[at]!, 10));
      expect(controls.enabled).toBe(false);
    } else {
      expect(camera.position.toArray()).toEqual(cameraListChange.free);
      expect(controls.enabled).toBe(true);
    }
  } finally { disposeShellI18nInstance(ui); }
});

it("keeps the mounted skin geometry and skeleton across edits with the same layout", () => {
  const ui = createShellI18nInstance("en");
  const scene = new Scene();
  const camera = new PerspectiveCamera();
  const group = Object.assign(new Group(), { __r3f: { root: { getState: () => ({
    scene, camera, controls: null, size: { width: 800, height: 600 }, invalidate: () => {},
  }) } } });
  const root = new Group();
  root.userData.world3dInstanceId = "node-0-0";
  const repeat = (values: number[]) => Array.from({ length: 3 }, () => values).flat();
  const source = geometryFromMesh({
    positions: skin.positions, normals: [], indices: skin.indices,
    joints: repeat([0, 0, 0, 0]), weights: repeat([1, 0, 0, 0]),
  });
  const material = new MeshBasicMaterial();
  const mesh = new Mesh(source, material) as Mesh & { skeleton?: Skeleton };
  root.add(mesh);
  group.add(root);
  scene.add(group);

  const groupRef = { current: group };
  const hostRef = { current: null };
  const keyBound = () => false;
  function Window({ translation, bind }: { translation: number; bind: number }) {
    const lane = laneOf({
      nodes: [0, translation].map(x => ({
        parent: -1, translation: [x, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], weights: [],
      })),
      clips: [],
    });
    lane.frame = new Matrix4().toArray();
    lane.skins = [{ joints: [1], inverseBind: { f32: base64(new Matrix4().makeTranslation(bind, 0, 0).elements) } }];
    lane.bindings = [{ instance: "node-0-0", node: 0, skin: 0 }];
    const reading = useRigReading(JSON.stringify(lane));
    return <UiI18nProvider instance={ui}>
      <WorldRig owner="model" drawable keyBound={keyBound} reading={reading} hostRef={hostRef} groupRef={groupRef} locale="en" />
    </UiI18nProvider>;
  }
  const draw = () => {
    scene.updateMatrixWorld(true);
    (scene.onBeforeRender as () => void)();
  };
  const posedX = () => mesh.getVertexPosition(0, new Vector3()).x;
  const view = render(<Window translation={stageRetain.start} bind={0} />);
  try {
    draw();
    expect(posedX()).toBe(stageRetain.start);
    const geometry = mesh.geometry;
    const skeleton = mesh.skeleton;
    expect(geometry).not.toBe(source);
    expect(skeleton).toBeDefined();
    const geometryDisposed = vi.fn();
    geometry.addEventListener("dispose", geometryDisposed);

    view.rerender(<Window translation={stageRetain.edited} bind={0} />);
    draw();
    expect(posedX()).toBe(stageRetain.edited);
    expect(mesh.geometry).toBe(geometry);
    expect(mesh.skeleton).toBe(skeleton);
    expect(geometryDisposed).not.toHaveBeenCalled();

    view.rerender(<Window translation={stageRetain.edited} bind={stageRetain.inverseBindOffset} />);
    draw();
    expect(posedX()).toBe(stageRetain.expectedIncompatible);
    expect(mesh.geometry).not.toBe(geometry);
    expect(mesh.skeleton).not.toBe(skeleton);
    expect(geometryDisposed).toHaveBeenCalledTimes(1);
  } finally {
    view.unmount();
    disposeShellI18nInstance(ui);
    source.dispose();
    material.dispose();
  }
});


it.each([
  { language: "en", notice: "A skin is inconsistent and is not applied.", stride: 4 },
  { language: "en", notice: "A skin is inconsistent and is not applied.", stride: 12 },
  { language: "de", notice: "Eine Haut ist inkonsistent und wird nicht angewendet.", stride: 4 },
  { language: "de", notice: "Eine Haut ist inkonsistent und wird nicht angewendet.", stride: 12 },
] as const)("keeps morphs and other skins when a skin is shortened in $language with $stride influences", async ({ language, notice, stride }) => {
  const ui = createShellI18nInstance(language);
  const scene = new Scene();
  const group = Object.assign(new Group(), { __r3f: { root: { getState: () => ({
    scene, camera: new PerspectiveCamera(), controls: null, size: { width: 800, height: 600 }, invalidate: () => {}, gl: { capabilities: { maxTextureSize: 128 } },
  }) } } });
  const root = new Group();
  root.userData.world3dInstanceId = "node-0-0";
  const repeat = (values: number[]) => Array.from({ length: 3 }, () => values).flat();
  const make = (joint: number, morph = false) => {
    const geometry = geometryFromMesh({ positions: skin.positions, normals: [], indices: skin.indices,
      joints: repeat([joint, ...Array(stride - 1).fill(0)]), weights: repeat([1, ...Array(stride - 1).fill(0)]),
      ...(morph ? { morphs: [{ positions: repeat(shortened.morph) }] } : {}),
    });
    const mesh = new Mesh(geometry, new MeshBasicMaterial());
    if (morph) mesh.updateMorphTargets();
    return mesh;
  };
  const changed = make(shortened.joint, true), other = make(0);
  root.add(changed, other); group.add(root); scene.add(group);
  const input = (count: number) => {
    const nodes = shortened.translations.map(x => ({ parent: -1, translation: [x, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], weights: [1] }));
    const lane = laneOf({ nodes, clips: [] });
    lane.frame = new Matrix4().toArray();
    lane.skins = [{ joints: nodes.slice(0, count).map((_, i) => i), inverseBind: { f32: base64(nodes.slice(0, count).flatMap(() => new Matrix4().elements)) } }];
    lane.bindings = [{ instance: "node-0-0", node: 0, skin: 0 }];
    return JSON.stringify(lane);
  };
  function Window({ count }: { count: number }) {
    return <UiI18nProvider instance={ui}><WorldRig owner="model" drawable keyBound={() => false} reading={useRigReading(input(count))} hostRef={{ current: null }} groupRef={{ current: group }} locale={language} /></UiI18nProvider>;
  }
  const draw = async () => { await act(async () => { scene.updateMatrixWorld(true); (scene.onBeforeRender as () => void)(); }); };
  const view = render(<Window count={2} />);
  try {
    await draw();
    expect(changed.getVertexPosition(0, new Vector3()).x).toBe(shortened.validWithMorph);
    view.rerender(<Window count={1} />);
    await draw();
    expect(view.getByRole("status").textContent).toBe(notice);
    expect(changed.getVertexPosition(0, new Vector3()).x).toBe(shortened.restWithMorph);
    expect(other.getVertexPosition(0, new Vector3()).x).toBe(shortened.otherSkin);
    view.rerender(<Window count={2} />);
    await draw();
    expect(view.queryByRole("status")).toBeNull();
    expect(changed.getVertexPosition(0, new Vector3()).x).toBe(shortened.validWithMorph);
    const indices = changed.geometry.getAttribute("skinIndex");
    indices.setW(0, 5); indices.needsUpdate = true;
    await draw();
    expect(view.getByRole("status").textContent).toBe(notice);
    expect(changed.getVertexPosition(0, new Vector3()).x).toBe(shortened.restWithMorph);
    indices.setW(0, 0); indices.needsUpdate = true;
    await draw();
    expect(view.queryByRole("status")).toBeNull();
    expect(changed.getVertexPosition(0, new Vector3()).x).toBe(shortened.validWithMorph);
    for (let vertex = 0; vertex < indices.count; vertex++) indices.setX(vertex, 0);
    indices.needsUpdate = true;
    await draw();
    expect(view.queryByRole("status")).toBeNull();
    expect(changed.getVertexPosition(0, new Vector3()).x).toBe(shortened.retargetedWithMorph);
    expect(changed.geometry.boundingBox!.containsPoint(changed.getVertexPosition(0, new Vector3()))).toBe(true);
  } finally {
    view.unmount(); disposeShellI18nInstance(ui);
    for (const mesh of [changed, other]) { mesh.geometry.dispose(); mesh.material.dispose(); }
  }
});
