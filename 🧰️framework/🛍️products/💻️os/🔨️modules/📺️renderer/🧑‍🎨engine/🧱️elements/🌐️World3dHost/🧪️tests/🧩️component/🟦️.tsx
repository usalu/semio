/** 🎬️ A World3d window mounts its scene's `toolRunTrace` lane for real in jsdom: the lane pages of
 * `🧫️fixtures/⏯️tool-run-trace-mount.json` travel as base64url lane text into `World3dHost`, which must mount one
 * live `THREE.InstancedMesh` per resident `(mesh, verdict)` carrying exactly the fixture's instance counts,
 * draw each through `meshesJson[mesh]`, publish the `data-tool-run-*` counters and paint provisional instances
 * with the dashed provisional outline. three.js is the oracle for instance matrices (`Matrix4.compose`).
 * WebGL is replaced as in `🧪️tests/🖱️world3d-interaction`; component gesture laws feed the original mounted
 * SceneGumball callbacks at the UnifiedGumball hardware seam while retaining host publication and guest completion. */
import "../🧊️scene-refs/🟦️.ts";
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { documentActivityForRootV1 } from "../../../📚️DocumentLibrary/🧭️session/🪟️activity/🟦️.ts";
import { WORLD_INSTANCE_BATCH_THRESHOLD } from "../../🧱️instance-layers/🧩️instance-batches/🟦️.ts";
import Ajv2020 from "ajv/dist/2020.js";
import type { UnifiedGumballProps } from "@semio-tech/ui-react";
import type { ComponentSceneHostProps } from "@semio-tech/framework";
import { createElement, type ReactNode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Box3, BufferGeometry, Float32BufferAttribute, Matrix4, Quaternion, Vector3, type InstancedMesh, type PerspectiveCamera } from "three";
import fixture from "../🧫️fixtures/⏯️tool-run-trace-mount.json" with { type: "json" };
import surfaceStackFixture from "../🧫️fixtures/surface-stack.json" with { type: "json" };
import markerMarqueeFixture from "../../🧫️fixtures/🔲️marker-marquee.json" with { type: "json" };
import dragGestureFixture from "../../🧫️fixtures/🧲️surface-drag-gesture.json" with { type: "json" };
import viewMenuFixture from "../../🧫️fixtures/🔍️view-menu.json" with { type: "json" };
import surfaceBrushFixture from "../../🧫️fixtures/🖌️surface-brush.json" with { type: "json" };
import itemMenuFixture from "../../🧫️fixtures/🖱️item-context-menu.json" with { type: "json" };
import menuOrderFixture from "../../🧫️fixtures/🖱️menu-event-order.json" with { type: "json" };
import contextPressFixture from "../../🧫️fixtures/🖱️context-press.json" with { type: "json" };
import markerLookFixture from "../../🧫️fixtures/🎨️marker-look.json" with { type: "json" };
import { worldMarkerColorV1 } from "../../🧱️instance-layers/🌪️vortex-markers/🎨️marker-look/🟦️.ts";
import computeLocaleFixture from "../🧫️fixtures/⏳️compute-locale.json" with { type: "json" };
import selectionEscapeFixture from "../🧫️fixtures/selection-escape.json" with { type: "json" };
import cameraFitRemount from "../🧫️fixtures/camera-fit-remount.json" with { type: "json" };
import keptPoseFixture from "../../🧫️fixtures/💾️kept-pose.json" with { type: "json" };
import { KeptViewDocumentContext, keptViewStorageKeyV1 } from "../../../💾️kept-view/🟦️.ts";
import { documentOpeningV1 } from "../../../🏛️ShellHost/🛟️browser-recovery/🟦️.ts";
import cameraSyncFixture from "../🧫️fixtures/📷️camera-sync.json" with { type: "json" };
import type { WorldCameraState } from "@semio-tech/framework/infinite/world/r3f";
import { usePreviewChannel, type PreviewChannel } from "../../../🛠️ShellHelpers/👻️preview-peers/🟦️.ts";
import {createMemoryStoragePort} from "@semio-tech/framework";
import {createShellScope, ShellScopeProvider, disposeShellI18nInstance} from "@semio-tech/ui-react";
import { base64UrlEncode } from "@semio-tech/framework/io/base64";
import { WorldMeshAsset, WorldMeshLoadingContext } from "../../⏳️mesh-loading/🟦️.tsx";
import { createWorldMeshLoading } from "../../⏳️mesh-loading/🟦️.ts";
import { WorldMeshHttpStatusError } from "../../🌐️http-mesh-transfer/🟦️.ts";
import { encodeToolRunTraceDelta, toolRunIdentityFromJson, toolRunTraceOpFromJson, ToolRunTraceStore, type ToolRunTraceCursor, type ToolRunTraceSubject } from "@semio-tech/framework/tool-run";

const recorded = vi.hoisted(() => ({ instanced: [] as { mesh: InstancedMesh; live: boolean }[], geometries: [] as BufferGeometry[], dashed: 0, frames: [] as ((state: unknown, delta: number) => void)[], camera: null as PerspectiveCamera | null, canvas: null as EventTarget | null, revealOnHover: false, gumball: null as UnifiedGumballProps | null, onCamera: undefined as ((pose: WorldCameraState) => void) | undefined }));

it("keeps a failed HTTP source out of the mesh child and retries it", async () => {
  const loading = createWorldMeshLoading(), attempts: Array<ReturnType<typeof Promise.withResolvers<unknown>>> = [], resets: string[] = [];
  const open = () => { const attempt = Promise.withResolvers<unknown>(); attempts.push(attempt); return { ready: attempt.promise, release() {} }; };
  const view = render(<WorldMeshLoadingContext.Provider value={loading}><WorldMeshAsset url="mesh-a" resetCache={url => resets.push(url)} openSource={open}><span>mesh child</span></WorldMeshAsset></WorldMeshLoadingContext.Provider>);
  expect(view.container.textContent).not.toContain("mesh child");
  await act(async () => attempts[0]!.reject(new WorldMeshHttpStatusError(404)));
  await vi.waitFor(() => expect(loading.getSnapshot().failed).toBe(1));
  expect(view.container.textContent).not.toContain("mesh child");
  await act(async () => loading.retryFailed());
  expect(resets).toEqual(["mesh-a"]);
  await vi.waitFor(() => expect(attempts).toHaveLength(2));
  await act(async () => attempts[1]!.resolve(undefined));
  await vi.waitFor(() => expect(view.container.textContent).toContain("mesh child"));
  view.unmount();
});

vi.mock("@semio-tech/ui-react", async (importOriginal) => {
  const actual = (await importOriginal()) as typeof import("@semio-tech/ui-react");
  return {
    ...actual,
    UnifiedGumball: (props: UnifiedGumballProps) => { recorded.gumball = props; return createElement("span", { "data-testid": "unified-gumball" }); },
    useUiDriver: () => {
      const driver = actual.useUiDriver();
      return recorded.revealOnHover ? { ...driver, gumball: "hover" as const } : driver;
    },
  };
});

vi.mock("three", async (importOriginal) => {
  const actual = (await importOriginal()) as typeof import("three");
  class RecordingBufferGeometry extends actual.BufferGeometry {
    constructor() {
      super();
      recorded.geometries.push(this);
    }
    toString() { return this.uuid; }
  }
  class RecordingInstancedMesh extends actual.InstancedMesh {
    constructor(...args: ConstructorParameters<typeof actual.InstancedMesh>) {
      super(...args);
      const entry = { mesh: this as InstancedMesh, live: true };
      recorded.instanced.push(entry);
      (this.material as import("three").Material).addEventListener("dispose", () => (entry.live = false));
    }
  }
  class RecordingLineDashedMaterial extends actual.LineDashedMaterial {
    constructor(...args: ConstructorParameters<typeof actual.LineDashedMaterial>) {
      super(...args);
      recorded.dashed += 1;
    }
  }
  return { ...actual, BufferGeometry: RecordingBufferGeometry, InstancedMesh: RecordingInstancedMesh, LineDashedMaterial: RecordingLineDashedMaterial };
});

vi.mock("../../🌤️view-environment/🟦️.ts", async (original) => ({ ...await original<typeof import("../../🌤️view-environment/🟦️.ts")>(), worldWebglAvailable: () => true }));

vi.mock("@react-three/fiber", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  const three = await import("three");
  const camera = new three.PerspectiveCamera(45, 1, 0.1, 1000);
  camera.position.set(10, -10, 10);
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld(true);
  recorded.camera = camera;
  const canvas = Object.assign(new EventTarget(), { clientWidth: 800, clientHeight: 800 });
  recorded.canvas = canvas;
  const state = { camera, events: { connected: canvas }, gl: { domElement: canvas }, scene: new three.Scene(), size: { width: 800, height: 800 }, raycaster: new three.Raycaster(), invalidate: () => {}, clock: { elapsedTime: 0 } };
  return {
    ...actual,
    useFrame: (callback: (value: typeof state, delta: number) => void) => void recorded.frames.push(callback as never),
    useThree: (selector?: (value: typeof state) => unknown) => (selector ? selector(state) : state),
    useLoader: () => null,
  };
});

vi.mock("@semio-tech/framework/infinite/world/r3f", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  const passthrough = ({ children }: { children?: ReactNode }) => createElement("div", null, children);
  return {
    ...actual,
    WorldCanvas: ({ children, overlay }: { children?: ReactNode; overlay?: ReactNode }) => createElement("div", { "data-testid": "world-canvas" }, overlay, children),
    WorldOrbitGated: ({ onCamera }: { onCamera: (pose: WorldCameraState) => void }) => { recorded.onCamera = onCamera; return null; },
    WorldOrbitViewControls: () => null,
    WorldProjectionRig: () => null,
    WorldOrbitViewSnapGateProvider: passthrough,
    WorldLodBridge: passthrough,
    WorldVolumeLayer: () => null,
    WorldReferenceLayer: () => null,
  };
});

import { setRuntimeDiagnostics } from "../../../🏛️ShellHost/🟦️.tsx";
import { World3dHost } from "../../🟦️.tsx";
import { WorldVortexMarkers } from "../../🧱️instance-layers/🌪️vortex-markers/🟦️.tsx";
import { world3dMarkerReleases } from "../../🔗️instance-selection/🟦️.ts";
import { allowsWorld3dCameraSync, World3dCameraSyncContext, World3dWindowViewStoreContext, World3dWindowViewStoreV1 } from "../../🪟️window-view-store/🟦️.tsx";
import { buildMeshVisuals, disposeMeshVisuals } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { world3dComponentInteractionTarget } from "../../🔗️instance-selection/🟦️.ts";
import { world3dGumballSelectionArgsV1, getWorldGumballTransformPreview } from "../../🧮️gumball-math/🟦️.ts";
import { WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { loadComponentSelectionMergesFixture, loadSceneComponentSourceFixture } from "@semio-tech/ui/testing/fixtures";
import { loadEngineVertexProvenanceFixture } from "@semio-tech/framework-3d-js/testing/fixtures";
import { loadPrimaryGeometryStyleFixture } from "@semio-tech/framework-os/modules/infinite/testing/fixtures";
import { SurfaceNameContext } from "../../../🗣️Interpreter/🏷️surface-name/🟦️.ts";

type Batch = { readonly mesh: number; readonly verdict: string; readonly count: number };

function sceneNode(toolRunTrace: string | null, world: Record<string, unknown> = {}, onAction: (action: { action: string; args?: Record<string, unknown> }) => Promise<void> = () => Promise.resolve(), requestContextMenu?: ComponentSceneHostProps["requestContextMenu"]) {
  return createElement(
    WindowInstanceIdContext.Provider,
    { value: "trace-window:1" },
    createElement(World3dHost as never, {
      node: {
        type: "componentScene",
        surfaceId: "trace-window",
        controllerId: "trace-app",
        componentKind: "world-3d",
        world3d: {
          cameraJson: JSON.stringify({ position: [10, -10, 10], target: [0, 0, 0], zoom: 1, fov: 45 }),
          meshesJson: JSON.stringify(fixture.meshes),
          instancesJson: JSON.stringify(fixture.instances),
          selectionJson: "{}",
          referencesJson: JSON.stringify([{ id: "forest-plan", url: "/forest.png", origin: [7, 0, 0.01], widthWorld: 50 }]),
          vorticesJson: "[]",
          attractionsJson: "[]",
          lodJson: JSON.stringify({ automaticLod: true, gridFactor: 10 }),
          interactionJson: '{"activeUtility":"select"}',
          toolRunTrace,
          ...world,
        },
      },
      onAction,
      requestContextMenu,
    }),
  );
}

function runFrames(): void {
  for (const frame of recorded.frames.splice(0)) frame({ camera: recorded.camera, clock: { elapsedTime: 0 } }, 0);
}

function mountedBatches(ledger: ToolRunTraceStore): Batch[] {
  const counts = new Map<string, Batch>();
  const matrix = new Matrix4();
  for (const { mesh } of recorded.instanced.filter((entry) => entry.live && entry.mesh.count > 0)) {
    const kinds = new Set<string>();
    for (let at = 0; at < mesh.count; at += 1) {
      mesh.getMatrixAt(at, matrix);
      const hit = [...ledger.records()].find(([, record]) => {
        if (record.subject.kind !== "instance3d") return false;
        const subject = record.subject as Extract<ToolRunTraceSubject, { kind: "instance3d" }>;
        const oracle = new Matrix4().compose(new Vector3(...subject.position), new Quaternion(...subject.rotation), new Vector3(subject.scale, subject.scale, subject.scale));
        return oracle.elements.every((value, index) => Math.abs(value - matrix.elements[index]!) < 1e-5);
      });
      expect(hit, `instance ${at} of a live batch matches no resident record`).toBeTruthy();
      const subject = hit![1].subject as Extract<ToolRunTraceSubject, { kind: "instance3d" }>;
      expect(mesh.geometry.getAttribute("position").count, "[TRACE] a batch must draw through meshesJson[mesh]").toBe(fixture.meshes[subject.mesh]!.data.positions.length / 3);
      kinds.add(`${subject.mesh}:${hit![1].verdict}`);
    }
    expect(kinds.size, "one instanced mesh carries exactly one (mesh, verdict)").toBe(1);
    const [key] = [...kinds];
    const [mesh0, verdict] = key!.split(":");
    const prior = counts.get(key!)?.count ?? 0;
    expect(prior, `${key} is mounted twice`).toBe(0);
    counts.set(key!, { mesh: Number(mesh0), verdict: verdict!, count: mesh.count });
  }
  return [...counts.values()].sort((a, b) => a.mesh - b.mesh || a.verdict.localeCompare(b.verdict));
}

const sortBatches = (batches: readonly Batch[]) => [...batches].sort((a, b) => a.mesh - b.mesh || a.verdict.localeCompare(b.verdict));

describe("🎬️ world 3d host tool run trace mount", () => {
  afterEach(() => {
    cleanup();
    recorded.instanced.length = 0;
    recorded.frames.length = 0;
    recorded.dashed = 0;
    recorded.camera?.position.set(10, -10, 10);
    setRuntimeDiagnostics(undefined);
    vi.restoreAllMocks();
  });

  it("keeps passive scenes navigable without publishing hover or selection", async () => {
    vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue({} as ReturnType<HTMLCanvasElement["getContext"]>);
    const law = (await import("../🧫️fixtures/👁️passive-world.json")).default;
    expect(new Ajv2020().validate({ type: "object", required: ["selection", "expectedActions"], properties: { selection: { type: "object", required: ["interactive"], properties: { interactive: { const: false } } }, expectedActions: { type: "array", maxItems: 0 } } }, law)).toBe(true);
    const actions: { action: string; args?: Record<string, unknown> }[] = [];
    const view = render(sceneNode(null, { selectionJson: JSON.stringify(law.selection), referencesJson: "[]" }, async (action) => { actions.push(action); }));
    try {
      runFrames();
      const world = view.container.querySelector(".semio-world-3d-host")!;
      const mesh = [...view.container.querySelectorAll("mesh")].map(element => {
        const key = Object.keys(element).find(name => name.startsWith("__reactProps$"));
        return key ? (element as unknown as Record<string, unknown>)[key] as { onPointerMove?: (event: unknown) => void; onClick?: (event: unknown) => void } : undefined;
      }).find(props => props?.onPointerMove && props.onClick);
      expect(mesh).toBeDefined();
      const hit = { faceIndex: 0, buttons: 0, shiftKey: false, ctrlKey: false, metaKey: false, stopPropagation: vi.fn() };
      await act(async () => { mesh!.onPointerMove!(hit); mesh!.onClick!(hit); });
      act(() => {
        world.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true, button: 0, clientX: 10, clientY: 10 }));
        world.dispatchEvent(new MouseEvent("pointermove", { bubbles: true, button: 0, clientX: 80, clientY: 80 }));
        world.dispatchEvent(new MouseEvent("pointerup", { bubbles: true, button: 0, clientX: 80, clientY: 80 }));
        recorded.onCamera!(cameraSyncFixture.pose as unknown as WorldCameraState);
      });
      expect(JSON.parse(world.getAttribute("data-viewport-camera-json")!).position).toEqual(cameraSyncFixture.pose.position);
      const target = new Vector3().fromArray(cameraSyncFixture.pose.target);
      const expectedOrbit = new Vector3().fromArray(cameraSyncFixture.pose.position).sub(target)
        .applyAxisAngle(new Vector3(0, 0, 1), law.keyboard.orbitDegrees * Math.PI / 180).add(target);
      act(() => { world.dispatchEvent(new KeyboardEvent("keydown", { key: law.keyboard.key, bubbles: true, cancelable: true })); });
      const position = JSON.parse(world.getAttribute("data-viewport-camera-json")!).position;
      expect(position).toEqual(expectedOrbit.toArray().map(value => Number(value.toFixed(law.keyboard.cameraDecimals))));
      expect(actions).toEqual(law.expectedActions);
    } finally { view.unmount(); }
  });

  it("discards a pending keyboard move when the world becomes passive", async () => {
    vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue({} as ReturnType<HTMLCanvasElement["getContext"]>);
    const law = (await import("../🧫️fixtures/👁️passive-world.json")).default;
    const actions: string[] = [];
    const onAction = async ({ action }: { action: string }) => { actions.push(action); };
    const scene = (interactive: boolean) => sceneNode(null, {
      selectionJson: JSON.stringify({ ...law.selection, interactive }),
      referencesJson: "[]",
    }, onAction);
    const view = render(scene(true));
    try {
      const world = view.container.querySelector(".semio-world-3d-host")!;
      const camera = world.getAttribute("data-viewport-camera-json");
      const press = () => world.dispatchEvent(new KeyboardEvent("keydown", { key: law.keyboard.key, bubbles: true, cancelable: true }));
      act(() => { press(); });
      expect(world.getAttribute("data-viewport-camera-json")).toEqual(camera);
      expect(actions).toEqual([]);
      view.rerender(scene(false));
      act(() => { press(); });
      expect(world.getAttribute("data-viewport-camera-json")).not.toEqual(camera);
      expect(actions).toEqual(law.expectedActions);
    } finally { view.unmount(); }
  });

  it("orbits with the advertised keyboard controls while a tool owns the whole viewport", async () => {
    vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue({} as ReturnType<HTMLCanvasElement["getContext"]>);
    const law = (await import("../🧫️fixtures/👁️passive-world.json")).default;
    const actions: string[] = [];
    for (const { locale, keyboard, other } of law.armedNavigation.languages) {
      if (locale !== "en" && locale !== "de") throw new Error(`Unsupported fixture language ${locale}`);
      const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: locale });
      const node = sceneNode(null, { selectionJson: JSON.stringify(law.armedNavigation.selection), referencesJson: "[]" },
        async ({ action }) => { actions.push(action); });
      const view = render(<ShellScopeProvider scope={scope}>{node}</ShellScopeProvider>);
      try {
        const world = view.container.querySelector(".semio-world-3d-host")!;
        const camera = JSON.parse(world.getAttribute("data-viewport-camera-json")!);
        const target = new Vector3().fromArray(camera.target);
        const expected = new Vector3().fromArray(camera.position).sub(target)
          .applyAxisAngle(new Vector3(0, 0, 1), law.keyboard.orbitDegrees * Math.PI / 180).add(target);
        act(() => {
          world.dispatchEvent(new KeyboardEvent("keydown", { key: law.keyboard.key, bubbles: true, cancelable: true }));
        });
        const position = JSON.parse(world.getAttribute("data-viewport-camera-json")!).position;
        expect(position).toEqual(expected.toArray().map(value => Number(value.toFixed(law.keyboard.cameraDecimals))));
        const description = world.getAttribute("aria-description");
        expect(description).toContain(keyboard);
        expect(description).not.toContain(other);
        expect(view.container.querySelector('[data-slot="world-navigation-hint"]')?.textContent).toContain(keyboard);
        expect(actions.filter(action => action === "translateSelection")).toEqual([]);
      } finally {
        view.unmount();
        disposeShellI18nInstance(scope.i18n);
      }
    }
  });

  it.each(cameraSyncFixture.cases)("keeps the camera local and syncs only to declared poses for $app.id", ({ app, publications }) => {
    vi.useFakeTimers();
    try {
      const onAction = vi.fn(async (_action: { action: string; args?: Record<string, unknown> }) => {});
      const before = recorded.camera!.position.clone();
      const expected = before.multiplyScalar(0.8).toArray();
      expect(cameraSyncFixture.pose.position).toEqual(expected);
      const view = render(createElement(World3dCameraSyncContext.Provider, { value: allowsWorld3dCameraSync(app) }, sceneNode(null, {}, onAction)));
      const world = view.container.querySelector(".semio-world-3d-host")!;
      expect(JSON.parse(world.getAttribute("data-viewport-camera-json")!).position).not.toEqual(expected);
      expect(recorded.onCamera).toBeDefined();
      act(() => recorded.onCamera!(cameraSyncFixture.pose as unknown as WorldCameraState));
      act(() => vi.advanceTimersByTime(1000));
      expect(JSON.parse(world.getAttribute("data-viewport-camera-json")!).position).toEqual(expected);
      const cameraActions = onAction.mock.calls.flatMap((args) => args).filter((action) => action.action === "setCamera");
      expect(cameraActions).toHaveLength(publications);
      if (publications > 0) expect(cameraActions[0]?.args).toMatchObject({ windowId: "trace-window:1", camera: { position: expected } });
    } finally {
      vi.useRealTimers();
    }
  });

  it.each(cameraSyncFixture.cases)("reports the shot viewport and the opening view only to declared poses for $app.id", ({ app, openingReports }) => {
    const { frame, viewport: [width, height] } = cameraSyncFixture.shot;
    vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(width!);
    vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(height!);
    const onAction = vi.fn(async (_action: { action: string; args?: Record<string, unknown>; provenance?: { origin: string } }) => {});
    const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
    const opening = documentActivityForRootV1(scope.rootRef).openingStateV1;
    opening.begin();
    try {
      const view = render(<ShellScopeProvider scope={scope}>{createElement(World3dCameraSyncContext.Provider, { value: allowsWorld3dCameraSync(app) }, sceneNode(null, { frameJson: JSON.stringify(frame) }, onAction))}</ShellScopeProvider>);
      const reports = onAction.mock.calls.map(([action]) => action).filter(({ action }) => action === "setCamera")
        .map(({ args, provenance }) => (args?.resized ? { resized: true } : { origin: provenance?.origin }));
      expect(reports.sort((left, right) => Number("origin" in left) - Number("origin" in right))).toEqual(openingReports);
      view.unmount();
    } finally {
      opening.end();
      disposeShellI18nInstance(scope.i18n);
    }
  });

  it("keeps local wheel navigation through delayed opening and wheel acknowledgements", async () => {
    vi.useFakeTimers();
    vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
    const law = cameraSyncFixture.delayedOpening;
    const fitted = new Vector3().fromArray(law.fitted);
    const target = new Vector3().fromArray(law.target);
    const moved = new Vector3().lerpVectors(fitted, target, law.wheelFraction).toArray();
    expect(moved).toEqual(law.moved);
    const pose = (position: readonly number[]): WorldCameraState => ({
      position: position as WorldCameraState["position"],
      target: [target.x, target.y, target.z], zoom: 1,
    });
    const onAction = vi.fn((_action: { action: string; args?: Record<string, unknown> }) => new Promise<void>(() => {}));
    const store = new World3dWindowViewStoreV1();
    const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
    const opening = documentActivityForRootV1(scope.rootRef).openingStateV1;
    const node = (position: readonly number[], fitRevision: number, sync = true) => <ShellScopeProvider scope={scope}>{
      createElement(World3dWindowViewStoreContext.Provider, { value: store },
        createElement(World3dCameraSyncContext.Provider, { value: sync },
          sceneNode(null, { instancesJson: "[]", referencesJson: "[]", cameraJson: JSON.stringify(pose(position)), fitJson: JSON.stringify({ enabled: false, revision: fitRevision }) }, onAction)))}
    </ShellScopeProvider>;
    const viewport = (view: ReturnType<typeof render>) => JSON.parse(view.container.querySelector(".semio-world-3d-host")!.getAttribute("data-viewport-camera-json")!).position;
    const sent = () => onAction.mock.calls.map(([action]) => action).filter(({ action }) => action === "setCamera");
    try {
      const first = render(node(law.seed, 1, false));
      act(() => recorded.onCamera!(pose(law.fitted)));
      first.unmount();

      opening.begin();
      const mounted = render(node(law.seed, 1));
      expect(sent()).toHaveLength(1);
      expect(sent()[0]).toMatchObject({ args: { camera: { position: law.fitted } }, provenance: { origin: "tick" } });
      opening.end();
      act(() => recorded.onCamera!(pose(moved)));
      act(() => vi.advanceTimersByTime(1000));
      expect(sent()).toHaveLength(2);
      expect(sent()[1]).toMatchObject({ args: { camera: { position: moved } } });
      expect(viewport(mounted)).toEqual(moved);
      mounted.unmount();

      const remounted = render(node(law.seed, 1));
      expect(viewport(remounted)).toEqual(moved);
      remounted.rerender(node(law.fitted, 1));
      expect(viewport(remounted)).toEqual(moved);
      remounted.rerender(node(moved, 1));
      expect(viewport(remounted)).toEqual(moved);
      remounted.rerender(node(law.external, 1));
      expect(viewport(remounted)).toEqual(law.external);
      remounted.rerender(node(law.fitted, 2));
      expect(viewport(remounted)).toEqual(law.fitted);
      remounted.unmount();
    } finally {
      opening.end();
      disposeShellI18nInstance(scope.i18n);
      vi.useRealTimers();
    }
  });

  it.each(keptPoseFixture.reopened.cases)("reopens $name", ({ name, posed, centred, projection, seen, zoom }) => {
    vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
    const { viewport: [width, height], sheet: [sheetWidth, sheetHeight], kept } = keptPoseFixture.reopened;
    vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(width!);
    vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(height!);
    const { original, positions, padding, firstRevision } = cameraFitRemount;
    const world = {
      fitJson: JSON.stringify({ enabled: centred, revision: firstRevision, padding }),
      frameJson: JSON.stringify({ width: sheetWidth, height: sheetHeight, shape: "rectangle" }),
      instancesJson: JSON.stringify([original]),
      meshesJson: JSON.stringify([{ id: original.meshId, data: { positions, indices: [0, 1, 2], normals: [] } }]),
    };
    const open = (document: string) => {
      recorded.camera!.position.set(10, -10, 10);
      recorded.camera!.zoom = 1;
      recorded.frames.length = 0;
      documentOpeningV1.loading(document);
      const view = render(createElement(KeptViewDocumentContext.Provider, { value: document }, sceneNode(null, world)));
      act(runFrames);
      act(() => documentOpeningV1.opened(document));
      act(runFrames);
      const shown = JSON.parse(view.container.querySelector(".semio-world-3d-host")!.getAttribute("data-viewport-camera-json")!);
      view.unmount();
      return shown;
    };
    const first = open(`first:${name}`);
    localStorage.setItem(keptViewStorageKeyV1(name), JSON.stringify({ "trace-window:1": { ...kept, fitRevision: firstRevision, projection, posed, viewport: seen } }));
    const reopened = open(name);
    if (zoom === null) {
      expect([reopened.position, reopened.target, reopened.zoom]).toEqual([first.position, first.target, first.zoom]);
    } else {
      expect([reopened.position, reopened.target]).toEqual([kept.position, kept.target]);
      expect(reopened.zoom).toBeCloseTo(zoom, 3);
    }
    const stored = JSON.parse(localStorage.getItem(keptViewStorageKeyV1(name))!)["trace-window:1"];
    expect([stored.posed, stored.viewport]).toEqual([posed, [width, height]]);
  });

  it("retains the first fitted camera when the same window remounts with edited geometry", () => {
    vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
    const { firstRevision, otherRevision, padding, original, added, positions } = cameraFitRemount;
    const store = new World3dWindowViewStoreV1();
    const scene = (revision: number, instances: readonly (typeof original)[]) =>
      createElement(World3dWindowViewStoreContext.Provider, { value: store }, sceneNode(null, {
        fitJson: JSON.stringify({ enabled: true, revision, padding }),
        instancesJson: JSON.stringify(instances.flatMap(instance =>
          Array.from({length: WORLD_INSTANCE_BATCH_THRESHOLD + 1}, (_, index) => ({...instance, id: `${instance.id}:${index}`})))),
        meshesJson: JSON.stringify([{ id: original.meshId, data: { positions, indices: [0, 1, 2], normals: [] } }]),
      }));
    const target = (view: ReturnType<typeof render>) => JSON.parse(view.container.querySelector(".semio-world-3d-host")!.getAttribute("data-viewport-camera-json")!).target;
    const center = (instances: readonly (typeof original)[]) => new Box3().setFromPoints(instances.flatMap(instance => {
      const points: Vector3[] = [];
      for (let i = 0; i < positions.length; i += 3) points.push(new Vector3().fromArray(positions, i).add(new Vector3().fromArray(instance.position)));
      return points;
    })).getCenter(new Vector3()).toArray();

    const opened = render(scene(firstRevision, [original]));
    act(runFrames);
    expect(target(opened)).toEqual(center([original]));
    opened.unmount();
    recorded.frames.length = 0;
    const edited = render(scene(firstRevision, [original, added]));
    act(runFrames);
    expect(target(edited)).toEqual(center([original]));
    edited.unmount();
    recorded.frames.length = 0;
    const other = render(scene(otherRevision, [original, added]));
    act(runFrames);
    expect(target(other)).toEqual(center([original, added]));
  });

  it("prints one gated accepted-frame receipt and only repeats when the live camera changes", () => {
    const info = vi.spyOn(console, "info").mockImplementation(() => undefined);
    setRuntimeDiagnostics(false);
    render(sceneNode(null));
    const runMountedFrames = () => {
      for (const frame of [...recorded.frames]) frame({ camera: recorded.camera, clock: { elapsedTime: 0 } }, 0);
    };
    runMountedFrames();
    expect(info).not.toHaveBeenCalled();

    setRuntimeDiagnostics(true);
    runMountedFrames();
    expect(info).toHaveBeenCalledTimes(1);
    const prefix = "[TRACE] react-world-frame ";
    const line = info.mock.calls[0]![0] as string;
    expect(line.startsWith(prefix)).toBe(true);
    const receipt = JSON.parse(line.slice(prefix.length)) as Record<string, any>;
    expect(receipt).toMatchObject({
      surfaceId: "trace-window",
      windowInstanceId: "trace-window:1",
      viewport: { width: 800, height: 800, aspect: 1 },
      references: [{ id: "forest-plan", origin: [7, 0, 0.01], widthWorld: 50 }],
      grid: { automaticLod: true, distanceReference: 100, gridFactor: 10 },
    });
    expect(receipt.camera).toMatchObject({ kind: "PerspectiveCamera", fov: 45, position: [10, -10, 10], target: [0, 0, 0] });
    expect(receipt.contentBounds).not.toBeNull();

    runMountedFrames();
    expect(info).toHaveBeenCalledTimes(1);
    recorded.camera!.position.x += 1;
    runMountedFrames();
    expect(info).toHaveBeenCalledTimes(2);
  });

  it("mounts one instanced mesh per (mesh, verdict) from the scene's toolRunTrace lane and publishes its counters", () => {
    const ledger = new ToolRunTraceStore(toolRunIdentityFromJson(fixture.identity as never), fixture.capacity, fixture.compactFloor);
    const view = render(sceneNode(null));
    const host = () => view.container.querySelector(".semio-world-3d-host") as HTMLElement;
    runFrames();
    expect(recorded.instanced.filter((entry) => entry.live)).toHaveLength(0);
    expect(host().getAttribute("data-tool-run-records")).toBe("0");
    expect(recorded.dashed, "every provisional instance paints the dashed provisional outline").toBe(fixture.provisionalOutlines);
    let cursor: ToolRunTraceCursor | null = null;
    for (const step of fixture.steps) {
      ledger.applyOps(step.ops.map((op) => toolRunTraceOpFromJson(op as never)));
      const delta = ledger.deltaAfter(cursor, Number.MAX_SAFE_INTEGER);
      view.rerender(sceneNode(base64UrlEncode(encodeToolRunTraceDelta(delta))));
      runFrames();
      cursor = { run: delta.identity.id.run, generation: delta.identity.generation, page: delta.next };
      expect(mountedBatches(ledger)).toEqual(sortBatches(step.batches));
      for (const [counter, value] of Object.entries(step.counters)) expect(host().getAttribute(`data-tool-run-${counter}`), counter).toBe(String(value));
      expect(host().getAttribute("data-tool-run-page")).toBe(String(delta.next));
    }
  });
});


describe("exact analytic component interaction targets", () => {
  afterEach(() => {
    cleanup();
    for (const geometry of recorded.geometries) geometry.dispose();
    recorded.geometries.length = 0;
    recorded.frames.length = 0;
  });
  it("keeps a hover-only gumball mounted through pointer leave until release", async () => {
    const source = (await import("../🧫️fixtures/🎯️analytic-component-target.json")).default;
    const fixture = (await import("../🧫️fixtures/🛠️gumball-component-events.json")).default;
    recorded.revealOnHover = true;
    const view = render(sceneNode(null, {
      meshesJson: JSON.stringify(source.meshes), instancesJson: JSON.stringify(source.instances), referencesJson: "[]",
      selectionJson: JSON.stringify({ ids: [fixture.owner], gumballActive: true, gumballTarget: fixture.positions[0], transformMode: "move" }),
    }));
    const mountedGumball = () => view.container.querySelector('[data-testid="unified-gumball"]');
    try {
      expect(mountedGumball()).toBeNull();
      await act(async () => { recorded.canvas!.dispatchEvent(new Event("pointerenter")); });
      expect(mountedGumball()).not.toBeNull();
      await act(async () => {
        recorded.gumball!.onDraggingChanged?.(true);
        recorded.canvas!.dispatchEvent(new Event("pointerleave"));
      });
      expect(mountedGumball()).not.toBeNull();
      await act(async () => { recorded.gumball!.onDraggingChanged?.(false); });
      expect(mountedGumball()).toBeNull();
    } finally {
      view.unmount();
      recorded.revealOnHover = false;
    }
  });
  it("pins live component gumball targets and waits for guest completion before the next stream", async () => {
    const fixture = (await import("../🧫️fixtures/🛠️gumball-component-events.json")).default;
    const source = (await import("../🧫️fixtures/🎯️analytic-component-target.json")).default;
    const three = await vi.importActual<typeof import("three")>("three");
    const pose = (position: number[]) => ({ position: position as [number, number, number], quaternion: [0, 0, 0, 1] as const, scale: [1, 1, 1] as const });
    for (const target of fixture.targets) {
      recorded.gumball = null;
      const actions: { action: string; args?: Record<string, unknown> }[] = [];
      let completeFirst!: () => void;
      const first = new Promise<void>(resolve => { completeFirst = resolve; });
      const onAction = (action: typeof actions[number]) => {
        if (action.action !== "translateSelection") return Promise.resolve();
        actions.push(action);
        return actions.length === 1 ? first : Promise.resolve();
      };
      const node = (captured: boolean) => sceneNode(null, {
        meshesJson: JSON.stringify(source.meshes), instancesJson: JSON.stringify(source.instances), referencesJson: "[]",
        selectionJson: JSON.stringify({ ids: captured ? [fixture.owner] : [], selectionMode: captured ? target.mode : "object", gumballSelectionIds: captured ? target.ids : [], gumballActive: true, gumballTarget: fixture.positions[0], gumballLiveDispatch: true, transformMode: "move" }),
      }, onAction);
      const view = render(node(true));
      try {
        expect(recorded.gumball).not.toBeNull();
        await act(async () => {
          recorded.gumball!.onDraggingChanged?.(true);
          recorded.gumball!.onDragStart?.("moveX", pose(fixture.positions[0]!));
          recorded.gumball!.onDrag?.("moveX", pose(fixture.positions[1]!));
        });
        expect(actions).toHaveLength(1);
        await act(async () => {
          recorded.gumball!.onDrag?.("moveX", pose(fixture.positions[2]!));
          recorded.gumball!.onDrag?.("moveX", pose(fixture.positions[3]!));
        });
        expect(actions, `${target.mode}: the guest has not completed the first stream`).toHaveLength(1);
        view.rerender(node(false));
        await act(async () => { completeFirst(); });
        expect(actions).toHaveLength(2);
        await act(async () => {
          recorded.gumball!.onDragEnd?.("moveX", pose(fixture.positions[0]!), pose(fixture.positions[4]!));
          recorded.gumball!.onDraggingChanged?.(false);
        });
        expect(actions.map(action => action.args)).toEqual(fixture.dispatches.map(delta => ({ surfaceId: "trace-window", windowId: "trace-window:1", mode: target.mode, ids: target.ids, ...delta })));
        const oracle = new three.Vector3(...fixture.positions[0] as [number, number, number]);
        for (const action of actions) oracle.applyMatrix4(new three.Matrix4().makeTranslation(Number(action.args!.dx), Number(action.args!.dy), Number(action.args!.dz)));
        expect(oracle.toArray()).toEqual(fixture.offset);
        expect(getWorldGumballTransformPreview("trace-app")).toBeNull();
      } finally {
        completeFirst();
        view.unmount();
      }
    }
  });
  it("clears the local preview and serializes a live abort after its in-flight stream", async () => {
    const fixture = (await import("../🧫️fixtures/🛠️gumball-component-events.json")).default;
    const source = (await import("../🧫️fixtures/🎯️analytic-component-target.json")).default;
    const target = fixture.targets[0]!;
    const pose = (position: number[]) => ({ position: position as [number, number, number], quaternion: [0, 0, 0, 1] as const, scale: [1, 1, 1] as const });
    for (const live of [false, true]) {
      recorded.gumball = null;
      const actions: Record<string, unknown>[] = [];
      let completeStream!: () => void;
      const firstStream = new Promise<void>(resolve => { completeStream = resolve; });
      const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
      let channel!: PreviewChannel;
      function Observe() {
        channel = usePreviewChannel("trace-app");
        return null;
      }
      const view = render(<ShellScopeProvider scope={scope}><Observe />{sceneNode(null, {
        meshesJson: JSON.stringify(source.meshes), instancesJson: JSON.stringify(source.instances), referencesJson: "[]",
        selectionJson: JSON.stringify({ ids: [fixture.owner], selectionMode: target.mode, gumballSelectionIds: target.ids, gumballActive: true, gumballTarget: fixture.positions[0], gumballLiveDispatch: live, transformMode: "move" }),
      }, action => {
        if (action.action !== "translateSelection") return Promise.resolve();
        actions.push(action.args!);
        return actions.length === 1 ? firstStream : Promise.resolve();
      })}</ShellScopeProvider>);
      try {
        const mountedGumball = recorded.gumball as UnifiedGumballProps | null;
        expect(mountedGumball?.onDragCancel).toBeTypeOf("function");
        await act(async () => {
          recorded.gumball!.onDraggingChanged?.(true);
          recorded.gumball!.onDragStart?.("moveX", pose(fixture.positions[0]!));
          recorded.gumball!.onDrag?.("moveX", pose(fixture.positions[1]!));
        });
        if (!live) expect(getWorldGumballTransformPreview(channel)).not.toBeNull();
        expect(getWorldGumballTransformPreview("trace-app")).toBeNull();
        await act(async () => {
          recorded.gumball!.onDrag?.("moveX", pose(fixture.positions[2]!));
          recorded.gumball!.onDraggingChanged?.(false);
          recorded.gumball!.onDragCancel?.("captureLost");
        });
        expect(actions).toHaveLength(live ? 1 : 0);
        expect(getWorldGumballTransformPreview("trace-app")).toBeNull();
        expect(getWorldGumballTransformPreview(channel)).toBeNull();
        await act(async () => { completeStream(); });
        expect(actions).toEqual(live ? fixture.cancelDispatches.map(delta => ({
          surfaceId: "trace-window", windowId: "trace-window:1", mode: target.mode, ids: target.ids, ...delta,
        })) : []);
      } finally {
        completeStream();
        view.unmount();
        disposeShellI18nInstance(scope.i18n);
      }
    }
  });
  it("pins live component gumball across a guest mesh and source refresh", async () => {
    const fixture = (await loadComponentSelectionMergesFixture());
    const row = fixture.gumball;
    const refresh = row.liveRefresh;
    const object = fixture.objects[row.object]!;
    const targets = row.ids.map(index => fixture.targets[index]!);
    const three = await vi.importActual<typeof import("three")>("three");
    const camera = new three.PerspectiveCamera(refresh.camera.fov, refresh.viewport[0]! / refresh.viewport[1]!, 0.1, 1000);
    camera.position.fromArray(refresh.camera.position);
    camera.up.fromArray(refresh.camera.up);
    camera.lookAt(new three.Vector3().fromArray(refresh.camera.target));
    camera.updateMatrixWorld(true);
    const raycaster = new three.Raycaster();
    const plane = new three.Plane(new three.Vector3(0, 0, 1), 0);
    const projected = refresh.pointers.map(pointer => {
      raycaster.setFromCamera(new three.Vector2(pointer[0]! * 2 / refresh.viewport[0]! - 1, 1 - pointer[1]! * 2 / refresh.viewport[1]!), camera);
      return raycaster.ray.intersectPlane(plane, new three.Vector3())!;
    });
    for (let index = 1; index < projected.length; index += 1) {
      expect(projected[index]!.x - projected[index - 1]!.x).toBeCloseTo(refresh.dispatches[index - 1]!.dx, 10);
    }
    const actions: { action: string; args?: Record<string, unknown> }[] = [];
    const onAction = (action: typeof actions[number]) => { if (action.action === "translateSelection") actions.push(action); return Promise.resolve(); };
    const node = (fresh: boolean) => sceneNode(null, {
      meshesJson: JSON.stringify([{ id: "analytic", data: { ...fixture.mesh, componentReferences: { face: [fixture.source.label] }, positions: fixture.mesh.positions.map((value, index) => value + (fresh ? refresh.positions[refresh.refreshAfter]![index % 3]! : 0)) } }]),
      instancesJson: JSON.stringify([{ id: object, meshId: "analytic", componentSource: { handle: fixture.source.handle, revision: fresh ? refresh.revision : fixture.source.revision } }]),
      cameraJson: JSON.stringify(refresh.camera), referencesJson: "[]",
      selectionJson: JSON.stringify({ ids: [object], selectionMode: row.mode, gumballSelectionIds: targets, gumballActive: true, gumballTarget: row.pivot, gumballLiveDispatch: true, transformMode: "move" }),
    }, onAction);
    const pose = (position: number[]) => ({ position: position as [number, number, number], quaternion: [0, 0, 0, 1] as const, scale: [1, 1, 1] as const });
    const view = render(node(false));
    try {
      expect(recorded.gumball).not.toBeNull();
      await act(async () => {
        recorded.gumball!.onDraggingChanged?.(true);
        recorded.gumball!.onDragStart?.("moveX", pose(refresh.positions[0]!));
        recorded.gumball!.onDrag?.("moveX", pose(refresh.positions[1]!));
      });
      expect(actions).toHaveLength(1);
      recorded.gumball = null;
      view.rerender(node(true));
      expect(recorded.gumball, "the actual refreshed scene still mounts its active gesture").not.toBeNull();
      await act(async () => { recorded.gumball!.onDrag?.("moveX", pose(refresh.positions[2]!)); });
      await act(async () => {
        recorded.gumball!.onDragEnd?.("moveX", pose(refresh.positions[0]!), pose(refresh.positions[3]!));
        recorded.gumball!.onDraggingChanged?.(false);
      });
      expect(actions.map(action => action.args)).toEqual(refresh.dispatches.map(delta => ({ surfaceId: "trace-window", windowId: "trace-window:1", mode: row.mode, ids: targets, ...delta })));
      const oracle = new three.Vector3();
      for (const action of actions) oracle.applyMatrix4(new three.Matrix4().makeTranslation(Number(action.args!.dx), Number(action.args!.dy), Number(action.args!.dz)));
      expect(oracle.toArray()).toEqual(refresh.offset);
      expect(getWorldGumballTransformPreview("trace-app")).toBeNull();
    } finally { view.unmount(); }
  });
  it("paints object-mode points with and without topology labels", async () => {
    const fixture = await loadEngineVertexProvenanceFixture();
    const position = fixture.cases.find(row => row.kind === "point")!.points.flat();
    const three = await vi.importActual<typeof import("three")>("three");
    const oracle = new three.Points(
      new three.BufferGeometry().setAttribute("position", new three.Float32BufferAttribute(position, 3)),
      new three.PointsMaterial({ sizeAttenuation: false }),
    );
    try {
      for (const vertexIds of [[], [0]]) {
        const data = { positions: position, normals: [], indices: [], vertexIds, edgeIds: [], edgePositions: [] };
        const view = render(sceneNode(null, {
          meshesJson: JSON.stringify([{ id: "neutral-point", data }]),
          instancesJson: JSON.stringify([{ id: "point@geometry#0", meshId: "neutral-point" }]),
          selectionJson: JSON.stringify({ ids: [], selectionMode: "object", targets: { mesh: true, vertex: false, edge: false, face: false } }),
          referencesJson: "[]",
        }));
        try {
          const painted = [...view.container.querySelectorAll("points")]
            .map(node => recorded.geometries.find(geometry => geometry.uuid === node.getAttribute("geometry")))
            .filter((geometry): geometry is BufferGeometry => Boolean(geometry));
          expect(painted).toHaveLength(1);
          expect(Array.from(painted[0]!.getAttribute("position").array)).toEqual(Array.from(oracle.geometry.getAttribute("position").array));
          expect(painted[0]!.getIndex()).toBeNull();
          expect(view.container.querySelectorAll("lineSegments")).toHaveLength(0);
        } finally {
          view.unmount();
        }
      }
    } finally {
      oracle.geometry.dispose();
      oracle.material.dispose();
    }
  });
  it("paints primary point and wire objects with the existing selection and hover palette", async () => {
    const fixture = (await loadPrimaryGeometryStyleFixture());
    const geometry = (await loadSceneComponentSourceFixture());
    const styling = await import("@semio-tech/ui-styling");
    const three = await vi.importActual<typeof import("three")>("three");
    styling.clearColorResolveCache();
    for (const name of fixture.geometry) {
      const row = geometry.zeroIndex.accepted.find(row => row.kind === name)!;
      const object = `${name}@geometry#0`;
      const positions = row.positions.flat();
      const data = { positions, normals: positions.map(() => 0), indices: [], vertexIds: row.vertexIds, edgePositions: row.edges.flat(2), edgeIds: row.edgeIds };
      const node = (state: typeof fixture.states[number]) => sceneNode(null, {
        meshesJson: JSON.stringify([{ id: name, data }]), instancesJson: JSON.stringify([{ id: object, meshId: name }]), referencesJson: "[]",
        selectionJson: JSON.stringify({ ids: state.selected ? [object] : [], hoveredId: state.hovered ? object : null, selectionMode: "object", targets: { mesh: true, vertex: false, edge: false, face: false } }),
      });
      const view = render(node(fixture.states[0]!));
      try {
        for (const state of fixture.states) {
          view.rerender(node(state));
          runFrames();
          const ref = styling.resolveColorHex(state.line);
          const oracle = name === "point" ? new three.PointsMaterial({ color: ref }) : new three.LineBasicMaterial({ color: ref });
          try {
            const material = view.container.querySelector(name === "point" ? "points > pointsmaterial" : "linesegments > linebasicmaterial");
            expect(material, `${name}/${state.name}: the primary physical visual remains mounted ${JSON.stringify([...view.container.querySelectorAll("linesegments,linebasicmaterial,points,pointsmaterial")].map(node => ({ tag: node.tagName, parent: node.parentElement?.tagName, color: node.getAttribute("color") })))}`).not.toBeNull();
            const painted = new three.Color(material!.getAttribute("color")!);
            expect(painted.getHexString(), `${name}/${state.name}: the original semantic line paint follows object chrome`).toBe(oracle.color.getHexString());
            expect(view.container.querySelectorAll("mesh")).toHaveLength(0);
          } finally { oracle.dispose(); }
        }
      } finally { view.unmount(); }
    }
  });
  it("projects exact analytic component selections across instances", async () => {
    const fixture = (await loadComponentSelectionMergesFixture());
    const three = await vi.importActual<typeof import("three")>("three");
    const indexed = new three.BufferGeometry().setAttribute("position", new three.Float32BufferAttribute(fixture.mesh.positions, 3)).setIndex(fixture.mesh.indices);
    const oracle = indexed.toNonIndexed();
    const meshes = [{ id: "selection-mesh", data: { ...fixture.mesh, componentReferences: { face: [fixture.source.label] } } }];
    const instances = fixture.objects.map((id, index) => ({ id, meshId: meshes[0]!.id, position: [index * 3, 0, 0], componentSource: { handle: fixture.source.handle, revision: fixture.source.revision } }));
    const node = (step: typeof fixture.steps[number]) => {
      const selection = { ids: step.selected.map(index => fixture.objects[index]), activeObjectId: step.active === null ? null : fixture.objects[step.active], componentIds: step.groups.map(Number), gumballSelectionIds: step.selected.map(index => fixture.targets[index]), granularity: "face", selectionMode: "face", targets: { mesh: false, vertex: false, edge: false, face: true }, hoveredComponent: null };
      expect(world3dGumballSelectionArgsV1(selection).ids).toEqual(step.selected.map(index => fixture.targets[index]));
      return sceneNode(null, { meshesJson: JSON.stringify(meshes), instancesJson: JSON.stringify(instances), selectionJson: JSON.stringify(selection), referencesJson: "[]" });
    };
    const view = render(node(fixture.steps[0]!));
    try {
      for (const step of fixture.steps) {
        view.rerender(node(step));
        runFrames();
        const overlays = [...view.container.querySelectorAll('[opacity="0.62"]')].map(material => {
          const mesh = material.parentElement!;
          const geometry = recorded.geometries.find(value => value.uuid === mesh.getAttribute("geometry"));
          expect(geometry, `${step.merge}: the mounted overlay retains its real Three geometry`).toBeDefined();
          expect(Array.from(geometry!.getAttribute("position").array), step.merge).toEqual(Array.from(oracle.getAttribute("position").array));
          const position = mesh.closest("group")!.getAttribute("position")!.split(",").map(Number);
          return fixture.objects[position[0]! / 3];
        }).sort();
        expect(overlays, `${step.merge}: every selected instance paints its selected component`).toEqual(step.selected.map(index => fixture.objects[index]).sort());
      }
      const refusalFixture = (await import("../🧫️fixtures/🎯️analytic-component-target.json")).default;
      for (const row of refusalFixture.overlayRefusals) {
        const selection = { ids: [fixture.objects[0]], activeObjectId: fixture.objects[0], componentIds: [0], gumballSelectionIds: row.targets, granularity: "face", selectionMode: "face", targets: { mesh: false, vertex: false, edge: false, face: true } };
        const currentMeshes = [{ ...meshes[0], data: { ...meshes[0]!.data, componentReferences: { face: row.labels } } }];
        view.rerender(sceneNode(null, { meshesJson: JSON.stringify(currentMeshes), instancesJson: JSON.stringify(instances), selectionJson: JSON.stringify(selection), referencesJson: "[]" }));
        runFrames();
        expect(view.container.querySelectorAll('[opacity="0.62"]'), row.name).toHaveLength(0);
      }
    } finally {
      view.unmount();
      indexed.dispose();
      oracle.dispose();
    }
  });

  it("excludes native surface sample sentinels from vertex picking", async () => {
    const fixture = (await import("../🧫️fixtures/🎯️analytic-component-target.json")).default;
    for (const row of fixture.vertexPickCases) {
      const visuals = buildMeshVisuals({ id: row.name, data: row.data });
      const oracle = new BufferGeometry().setAttribute("position", new Float32BufferAttribute(row.expectedPositions, 3));
      try {
        expect(visuals.vertexPick?.vertexIds ?? [], row.name).toEqual(row.expectedIds);
        expect(Array.from(visuals.vertexPick?.geometry.getAttribute("position").array ?? []), row.name).toEqual(Array.from(oracle.getAttribute("position").array));
        for (const group of row.expectedIds) {
          const target = world3dComponentInteractionTarget([{ ...fixture.instances[0], meshId: row.name }], [{ id: row.name, data: row.data }], fixture.instances[0].id, "vertex", group);
          expect(target?.id.split("~")[2], row.name).toBe(row.data.componentReferences.vertex[group]);
        }
        expect(world3dComponentInteractionTarget([{ ...fixture.instances[0], meshId: row.name }], [{ id: row.name, data: row.data }], fixture.instances[0].id, "vertex", 4294967295)).toBeUndefined();
      } finally {
        disposeMeshVisuals(visuals);
        oracle.dispose();
      }
    }
  });
  it("retains zero-index analytic wire and point buffers and exact source admission", async () => {
    const fixture = (await loadSceneComponentSourceFixture());
    const three = await vi.importActual<typeof import("three")>("three");
    for (const row of fixture.zeroIndex.accepted) {
      const positions = row.positions.flat();
      const edges = row.edges.flat(2);
      const data = { positions, normals: positions.map(() => 0), indices: [], vertexIds: row.vertexIds, edgePositions: edges, edgeIds: row.edgeIds };
      const visuals = buildMeshVisuals({ id: row.kind, data });
      const oracle = new three.BufferGeometry().setAttribute("position", new three.Float32BufferAttribute(positions, 3)).setIndex([]);
      const edgeOracle = new three.BufferGeometry().setAttribute("position", new three.Float32BufferAttribute(edges, 3));
      try {
        const aabb = (...geometries: readonly (import("three").BufferGeometry | null)[]) => {
          const box = new three.Box3();
          for (const geometry of geometries) {
            if (geometry === null || geometry.getAttribute("position").count === 0) continue;
            geometry.computeBoundingBox();
        edgeOracle.computeBoundingBox();
            box.union(geometry.boundingBox!);
          }
          return [box.min.toArray(), box.max.toArray()];
        };
        visuals.geometry!.computeBoundingBox();
        oracle.computeBoundingBox();
        edgeOracle.computeBoundingBox();
        visuals.edge?.computeBoundingBox();
        const bounds = visuals.geometry!.boundingBox!.clone();
        if (visuals.edge?.boundingBox) bounds.union(visuals.edge.boundingBox);
        const oracleBounds = oracle.boundingBox!.clone().union(edgeOracle.boundingBox!);
        expect(visuals.geometry!.getIndex()?.count ?? 0, row.kind).toBe(oracle.getIndex()!.count);
        expect(Array.from(visuals.vertexPick?.geometry.getAttribute("position").array ?? []), row.kind).toEqual(row.vertexIds.length ? Array.from(oracle.getAttribute("position").array) : []);
        expect(visuals.vertexPick?.vertexIds ?? [], row.kind).toEqual(row.vertexIds);
        expect(Array.from(visuals.edge?.getAttribute("position").array ?? []), row.kind).toEqual(Array.from(edgeOracle.getAttribute("position").array));
        expect(aabb(visuals.geometry, visuals.edge), row.kind).toEqual(row.bounds);
        expect(aabb(oracle, edgeOracle), row.kind).toEqual(row.bounds);
      } finally {
        disposeMeshVisuals(visuals);
        oracle.dispose();
        edgeOracle.dispose();
      }
    }
    const objectId = "source@solid#0";
    const instances = [{ id: objectId, meshId: "source", componentSource: fixture.source }];
    const meshes = [{ id: "source", data: { positions: [], normals: [], indices: [], componentReferences: fixture.admission.references } }];
    for (const row of fixture.admission.cases) {
      const target = world3dComponentInteractionTarget(instances, meshes, objectId, row.kind, row.group);
      expect(target, JSON.stringify(row)).toEqual(row.eligible ? { granularity: row.kind, id: `${objectId}.${row.kind}.${row.group}~${fixture.source.handle}~${row.label}~${fixture.source.revision}` } : undefined);
    }
  });

  it("reads an already mapped group exactly once and preserves uint64 labels", async () => {
    const fixture = (await import("../🧫️fixtures/🎯️analytic-component-target.json")).default;
    const geometry = new BufferGeometry().setAttribute("position", new Float32BufferAttribute(fixture.meshes[0].data.positions, 3)).setIndex(fixture.meshes[0].data.indices);
    geometry.addGroup(0, 3, 0);
    expect(geometry.groups[0].count / 3).toBe(1);
    for (const row of fixture.cases) expect(world3dComponentInteractionTarget(fixture.instances, fixture.meshes, fixture.instances[0].id, row.mode, row.group)).toEqual({ granularity: row.mode, id: row.target });
    for (const row of fixture.invalid) expect(world3dComponentInteractionTarget(fixture.instances, fixture.meshes, fixture.instances[0].id, row.mode, row.group)).toBeUndefined();
    expect(world3dComponentInteractionTarget(fixture.instances, [], fixture.instances[0].id, "edge", 1)).toBeUndefined();
    const duplicate = [{ ...fixture.meshes[0], data: { ...fixture.meshes[0].data, componentReferences: { edge: ["9007199254740993", "9007199254740993"] } } }];
    expect(world3dComponentInteractionTarget(fixture.instances, duplicate, fixture.instances[0].id, "edge", 1)).toBeUndefined();
    for (const source of fixture.invalidSources) expect(world3dComponentInteractionTarget([{ ...fixture.instances[0], componentSource: source }], fixture.meshes, fixture.instances[0].id, "edge", 1)).toBeUndefined();
    for (const label of fixture.invalidLabels) expect(world3dComponentInteractionTarget(fixture.instances, [{ ...fixture.meshes[0], data: { ...fixture.meshes[0].data, componentReferences: { edge: ["1", label] } } }], fixture.instances[0].id, "edge", 1)).toBeUndefined();
    geometry.dispose();
  });
  it("selects a curve-only wire through the same mounted line the hover answers", async () => {
    const actions: { action: string; args?: Record<string, unknown> }[] = [];
    const onAction = async (action: { action: string; args?: Record<string, unknown> }) => { actions.push(action); };
    const edgePositions = [0, 0, 0, 2, 0, 0, 2, 0, 0, 2, 1.5, 0, 2, 1.5, 0, 0, 1.5, 0, 0, 1.5, 0, 0, 0, 0];
    const view = render(sceneNode(null, {
      domainId: "graph", domainGranularityId: "handle",
      meshesJson: JSON.stringify([{ id: "eval-rect@wire#0", data: { positions: [], normals: [], indices: [], edgePositions, edgeIds: [] } }]),
      instancesJson: JSON.stringify([{ id: "eval-rect@wire#0", meshId: "eval-rect@wire#0", interactionId: "rect@wire", position: [0, 0, 0] }]),
      referencesJson: "[]",
      selectionJson: JSON.stringify({ ids: [], hoveredIds: [], selectionMode: "object" }),
    }, onAction));
    try {
      runFrames();
      const lines = [...view.container.querySelectorAll("linesegments")];
      expect(lines).toHaveLength(1);
      const key = Object.keys(lines[0]!).find(name => name.startsWith("__reactProps$"))!;
      const props = (lines[0] as unknown as Record<string, unknown>)[key] as { onClick?: (event: unknown) => void; onPointerMove?: (event: unknown) => void };
      const hit = { index: 0, distance: 1, intersections: [], buttons: 0, shiftKey: false, ctrlKey: false, metaKey: false, stopPropagation: vi.fn() };
      await act(async () => { props.onPointerMove!(hit); props.onClick!(hit); });
      const hover = actions.filter(action => action.action === "interactionHover");
      const select = actions.filter(action => action.action === "interactionSelect");
      expect(hover).toHaveLength(1);
      expect(select).toHaveLength(1);
      expect(JSON.parse(String(select[0]!.args!.targets))).toEqual(JSON.parse(String(hover[0]!.args!.targets)));
      expect(JSON.parse(String(select[0]!.args!.targets))).toEqual([{ granularity: "handle", id: "rect@wire" }]);
      expect(select[0]!.args!.merge).toBe("replace");
    } finally { view.unmount(); }
  });
  it("dispatches current analytic component hits and clears malformed or stale source targets through mounted handlers", async () => {
    const fixture = (await import("../🧫️fixtures/🎯️analytic-component-target.json")).default;
    const law = fixture.mountedAdmissions;
    const actions: { action: string; args?: Record<string, unknown> }[] = [];
    const onAction = async (action: { action: string; args?: Record<string, unknown> }) => { actions.push(action); };
    const node = (row: typeof law.cases[number]) => sceneNode(null, {
      domainId: law.domain,
      meshesJson: JSON.stringify([{ ...fixture.meshes[0], data: { ...fixture.meshes[0].data, faceIds: [law.faceGroup], componentReferences: { face: row.labels } } }]),
      instancesJson: JSON.stringify([{ ...fixture.instances[0], componentSource: row.source }]),
      selectionJson: JSON.stringify({ ids: [fixture.instances[0].id], activeObjectId: fixture.instances[0].id, componentIds: [law.faceGroup], gumballSelectionIds: row.selectedTargets, granularity: "face", selectionMode: "face", targets: { mesh: false, vertex: false, edge: false, face: true } }),
      interactionJson: JSON.stringify({ granularity: "face", activeUtility: "select" }),
      referencesJson: "[]",
    }, onAction);
    const view = render(node(law.cases[0]!));
    try {
      for (const row of law.cases) {
        view.rerender(node(row));
        runFrames();
        actions.length = 0;
        expect(view.container.querySelectorAll('[opacity="0.62"]'), row.name).toHaveLength(row.expectedOverlayCount);
        const props = [...view.container.querySelectorAll("mesh")].map(element => {
          const key = Object.keys(element).find(key => key.startsWith("__reactProps$"));
          return key ? (element as unknown as Record<string, unknown>)[key] as { onClick?: (event: unknown) => void; onPointerMove?: (event: unknown) => void } : undefined;
        }).find(props => props?.onClick && props.onPointerMove);
        expect(props, `${row.name}: the mounted original mesh retains both hardware callbacks`).toBeDefined();
        const hit = { faceIndex: law.faceIndex, buttons: 0, shiftKey: false, ctrlKey: false, metaKey: false, stopPropagation: vi.fn() };
        await act(async () => { props!.onClick!(hit); props!.onPointerMove!(hit); });
        const selection = actions.filter(action => action.action === "interactionSelect");
        const hover = actions.filter(action => action.action === "interactionHover");
        expect(selection, row.name).toHaveLength(1);
        expect(hover, row.name).toHaveLength(1);
        const expected = row.expectedTarget ? [{ granularity: "face", id: row.expectedTarget }] : [];
        expect(JSON.parse(String(selection[0]!.args!.targets)), row.name).toEqual(expected);
        expect(JSON.parse(String(hover[0]!.args!.targets)), row.name).toEqual(expected);
        expect(selection[0]!.args!.domainId).toBe(law.domain);
        expect(hover[0]!.args!.domainId).toBe(law.domain);
        expect(actions.some(action => ["worldPick", "setHover", "gumballSelection"].includes(action.action))).toBe(false);
      }
    } finally { view.unmount(); }
  });

});


describe("world compute explicit locale", () => {
  it("keeps a rig fault and terrain feedback inside the same surface until the rig leaves", () => {
    const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "de" });
    const scene = (rigJson?: string) => <ShellScopeProvider scope={scope}>{sceneNode(null, { terrainJson: "{}", rigJson, statusJson: JSON.stringify(computeLocaleFixture.status) })}</ShellScopeProvider>;
    const mounted = render(scene(surfaceStackFixture.invalidRig));
    try {
      const stack = mounted.container.querySelector('[data-slot="surface-control-stack"]')!;
      const hud = stack.querySelector('[data-slot="terrain-hud"]')!;
      const fault = stack.querySelector<HTMLElement>('[data-slot="rig-fault"]')!;
      expect(fault.parentElement === stack).toBe(true);
      expect(fault.hasAttribute("data-shared-border-frame")).toBe(true);
      expect(hud.querySelector('[data-slot="world-compute-status"]')).toBeTruthy();
      const message = fault.querySelector("p")!;
      message.focus();
      message.dispatchEvent(new Event("pointerdown", { bubbles: true }));
      expect(document.activeElement === message).toBe(true);
      mounted.rerender(scene());
      expect(stack.children).toHaveLength(1);
      expect(stack.contains(hud)).toBe(true);
    } finally {
      mounted.unmount();
      disposeShellI18nInstance(scope.i18n);
    }
  });

  afterEach(cleanup);
  it("mounts localized progress and dispatches the current cancellation button", async () => {
    const validate = new Ajv2020().compile({type:"object", required:["status","locales","progress"], properties:{status:{type:"object",required:["phaseLabel","cancelAction","cancelArgs","progress"]},locales:{type:"array",minItems:2,items:{type:"object",required:["locale","phase","cancel","viewport"]}},progress:{type:"string"}}});
    expect(validate(computeLocaleFixture)).toBe(true);
    for (const row of computeLocaleFixture.locales) {
      const cancel = vi.fn(() => Promise.resolve());
      const scope = createShellScope({storage:createMemoryStoragePort(),initialLocale:new Intl.Locale(row.locale).language as "en" | "de"});
      const mounted = render(<ShellScopeProvider scope={scope}>{sceneNode(null, {statusJson:JSON.stringify(computeLocaleFixture.status)}, cancel)}</ShellScopeProvider>);
      const status = mounted.container.querySelector('[data-slot="world-compute-status"]');
      expect(status?.getAttribute("role")).toBe("status");
      expect(status?.getAttribute("aria-busy")).toBe("true");
      const viewport = mounted.getByRole("group", {name: row.viewport});
      expect(viewport.tabIndex).toBe(0);
      expect(viewport.contains(status ?? null)).toBe(true);
      expect(mounted.getByText(row.phase)).toBeTruthy();
      expect(mounted.getByText(computeLocaleFixture.progress)).toBeTruthy();
      const rail = status?.closest('[data-slot="world-view-overlay-rail"]');
      expect(rail?.getAttribute("data-shared-border-scroll")).toBe("vertical");
      expect(rail?.parentElement?.hasAttribute("data-shared-border-frame")).toBe(true);
      expect(status?.hasAttribute("data-shared-border-cell")).toBe(true);
      const button = mounted.getByRole("button", {name:row.cancel});
      button.focus();
      button.dispatchEvent(new Event("pointerdown", { bubbles: true }));
      expect(document.activeElement === button).toBe(true);
      expect(button.getAttribute("data-cancel-action")).toBe(computeLocaleFixture.status.cancelAction);
      expect(button.getAttribute("data-cancel-run-id")).toBe(computeLocaleFixture.cancelIdentity.runId);
      expect(button.getAttribute("data-cancel-generation")).toBe(String(computeLocaleFixture.cancelIdentity.generation));
      expect(status?.getAttribute("data-compute-units-done")).toBe(String(computeLocaleFixture.status.progress.unitsDone));
      expect(status?.getAttribute("data-compute-units-total")).toBe(String(computeLocaleFixture.status.progress.unitsTotal));
      await act(async () => {button.click();});
      expect(cancel).toHaveBeenCalledTimes(1);
      expect(cancel).toHaveBeenCalledWith({...computeLocaleFixture.dispatch,action:computeLocaleFixture.status.cancelAction,args:{...computeLocaleFixture.dispatch.args,...computeLocaleFixture.status.cancelArgs}});
      mounted.unmount();
      disposeShellI18nInstance(scope.i18n);
    }
  });
  it("takes the focusable viewport's name from the window that surrounds it", () => {
    const scope = createShellScope({storage:createMemoryStoragePort(),initialLocale:"en"});
    const mounted = render(<ShellScopeProvider scope={scope}><SurfaceNameContext.Provider value="Model view of the ground floor">{sceneNode(null, {})}</SurfaceNameContext.Provider></ShellScopeProvider>);
    expect(mounted.getByRole("group", {name: "Model view of the ground floor"}).tabIndex).toBe(0);
    mounted.unmount();
    disposeShellI18nInstance(scope.i18n);
  });
  it("requires an explicit supported language without choosing a default", () => {
    for (const locale of computeLocaleFixture.absentLocales) {
      if (locale) {
        expect(() => createShellScope({storage:createMemoryStoragePort(),initialLocale:locale as "en" | "de"})).toThrow("Shell locale requires an explicit supported language source");
        continue;
      }
      expect(() => createShellScope({storage:createMemoryStoragePort(),initialLocale:undefined as unknown as "en" | "de"})).toThrow("Shell locale requires an explicit supported language source");
      const node = sceneNode(null, {statusJson:JSON.stringify(computeLocaleFixture.status)});
      const mounted = render(node);
      const status = mounted.container.querySelector('[data-slot="world-compute-status"]');
      expect(mounted.container.querySelector('[data-slot="world-compute-cancel"]')).toBeNull();
      expect(status?.hasAttribute("data-language-required")).toBe(true);
      expect(status?.closest(".semio-world-3d-host")?.hasAttribute("aria-label")).toBe(false);
      expect(status?.textContent).toBe("");
      mounted.unmount();
    }
  });
});

it("paints each projected instance and gives the local ray the hover while inside the pane", async () => {
  const { createWorldInstanceChromeStore } = await import("../../🧱️instance-layers/🪟️instance-chrome-store/🟦️.ts");
  const fixture = (await import("../🧫️fixtures/hovered-instances.json")).default;
  const store = createWorldInstanceChromeStore();
  const stamp = (selection: { hoveredId: string | null; hoveredIds: string[] }) => store.setSnapshot({
    selectedIds: new Set(), hoveredId: selection.hoveredId, hoveredIds: new Set(selection.hoveredIds), hoveredKindId: null, previewInstanceIds: null,
  });
  stamp(fixture.selection);
  let published = 0;
  const unsubscribe = store.subscribe(() => { published++; });
  for (const [index, row] of fixture.cases.entries()) {
    if ("selection" in row && row.selection) stamp(row.selection);
    store.setLocalHover("local" in row ? row.local : undefined);
    expect(fixture.instances.filter(instance => store.isHovered(instance.id)).map(instance => instance.id), "turn " + index).toEqual(row.expected);
    expect(published).toBe(index);
  }
  unsubscribe();
});

it("paints and clears the full scene hover group without replacing shared geometry", async () => {
  const fixture = (await import("../🧫️fixtures/hovered-instances.json")).default;
  const styles = await loadPrimaryGeometryStyleFixture();
  const styling = await import("@semio-tech/ui-styling");
  const three = await vi.importActual<typeof import("three")>("three");
  const neutral = styles.states.find(state => !state.hovered && !state.selected)!;
  styling.clearColorResolveCache();
  const hover = styles.states.find(state => state.hovered && !state.selected)!;
  const expectedPaint = (marked: boolean) => new three.Color(styling.resolveColorHex((marked ? hover : neutral).line)).getHexString();
  const positions = [0, 0, 0, 1, 0, 0];
  const data = { positions, normals: [], indices: [], edgePositions: positions };
  const meshesJson = JSON.stringify([{ id: "surface", data }, { id: "edge", data }]);
  const instancesJson = JSON.stringify(fixture.instances.map((instance, index) => ({ ...instance, position: [3 * index, 0, 0] })));
  const node = (selection: { hoveredId: string | null; hoveredIds: readonly string[] }) => sceneNode(null, {
    meshesJson, instancesJson, referencesJson: "[]",
    selectionJson: JSON.stringify({ ...selection, ids: [], selectionMode: "object", targets: { mesh: true, vertex: false, edge: false, face: false } }),
  });
  const view = render(node(fixture.selection));
  const geometryByInstance = new Map<string, string>();
  try {
    for (const selection of [fixture.selection, { hoveredId: fixture.selection.hoveredId, hoveredIds: [] }]) {
      view.rerender(node(selection));
      runFrames();
      const painted = new Map<string, string>();
      for (const material of view.container.querySelectorAll("linesegments > linebasicmaterial")) {
        const position = material.closest("group")!.getAttribute("position")!.split(",").map(Number);
        const id = fixture.instances[position[0]! / 3]!.id;
        const geometry = material.parentElement!.getAttribute("geometry")!;
        expect(geometry).toBeTruthy();
        if (geometryByInstance.has(id)) expect(geometry).toBe(geometryByInstance.get(id));
        geometryByInstance.set(id, geometry);
        painted.set(id, new three.Color(material.getAttribute("color")!).getHexString());
      }
      expect(painted.size).toBe(fixture.instances.length);
      for (const instance of fixture.instances) expect(painted.get(instance.id), instance.id).toBe(expectedPaint(selection.hoveredIds.includes(instance.id)));
    }
  } finally {
    view.unmount();
  }
});

it("hands authored hover to another window without mistaking delayed own echoes for a handoff", async () => {
  const { createWorldInstanceChromeStore } = await import("../../🧱️instance-layers/🪟️instance-chrome-store/🟦️.ts");
  const fixture = (await import("../🧫️fixtures/hovered-instances.json")).default;
  const store = createWorldInstanceChromeStore("preview:1");
  for (const [index, step] of fixture.handoff.entries()) {
    if (step.selection) {
      const { hoveredId, hoveredIds, hoverSourceWindowId, selected } = step.selection;
      store.setSnapshot({
        hoveredId, hoveredIds: new Set(hoveredIds), hoverSourceWindowId,
        selectedIds: new Set(selected ?? []), hoveredKindId: null, previewInstanceIds: null,
      });
    }
    if ("local" in step) store.setLocalHover(step.local);
    expect(fixture.instances.filter(instance => store.isHovered(instance.id)).map(instance => instance.id), "turn " + index).toEqual(step.expected);
  }
});

it("paints the authored local hover group before its echo", async () => {
  const { createWorldInstanceChromeStore } = await import("../../🧱️instance-layers/🪟️instance-chrome-store/🟦️.ts");
  const { world3dInstanceHoverGroups } = await import("../../🔗️instance-selection/🟦️.ts");
  const fixture = (await import("../🧫️fixtures/🎯️grouped-hover.json")).default;
  const cases = fixture.cases.filter(test => test.expectedPaint);
  const instances = cases.map(({ instance: { id, hoverTargets } }) => ({ id, hoverTargets }));
  const store = createWorldInstanceChromeStore("viewport");
  const staleEcho = instances[2]!.id;
  const snapshot = {
    selectedIds: new Set<string>(), hoveredId: staleEcho, hoveredIds: new Set([staleEcho]),
    hoverSourceWindowId: "viewport", hoveredKindId: null, previewInstanceIds: null,
  };
  const painted = () => instances.filter(instance => store.isHovered(instance.id)).map(instance => instance.id);
  store.setSnapshot({ ...snapshot, localHoverGroups: world3dInstanceHoverGroups(instances) });
  for (const row of cases) {
    store.setLocalHover(row.instance.id);
    expect(painted(), row.name).toEqual(row.expectedPaint);
  }
  store.setLocalHover(null);
  expect(painted()).toEqual([]);
  store.setLocalHover(undefined);
  expect(painted()).toEqual([staleEcho]);
  store.setLocalHover(instances[0]!.id);
  store.setSnapshot({ ...snapshot, localHoverGroups: world3dInstanceHoverGroups([instances[0]!]) });
  expect(painted()).toEqual([instances[0]!.id]);
});

it("paints all coincident authored lines on local viewport pointer moves", async () => {
  const fixture = (await import("../🧫️fixtures/🎯️grouped-hover.json")).default;
  const cases = fixture.cases.filter(row => row.expectedPaint);
  const styles = await loadPrimaryGeometryStyleFixture();
  const styling = await import("@semio-tech/ui-styling");
  const three = await vi.importActual<typeof import("three")>("three");
  const neutral = styles.states.find(state => !state.hovered && !state.selected)!;
  const active = styles.states.find(state => state.hovered && !state.selected)!;
  styling.clearColorResolveCache();
  const paint = (color: string) => new three.Color(styling.resolveColorHex(color)).getHexString();
  const positions = [0, 0, 0, 1, 0, 0];
  const data = { positions, normals: [], indices: [], edgePositions: positions };
  const mounted = render(sceneNode(null, {
    domainId: "procedural", domainGranularityId: "handle",
    meshesJson: JSON.stringify([{ id: "axis", data }]),
    instancesJson: JSON.stringify(cases.map(({ instance }, index) => ({ ...instance, position: [index * 3, 0, 0] }))),
    referencesJson: "[]",
    selectionJson: JSON.stringify({ ids: [], hoveredIds: [], selectionMode: "object", targets: { mesh: true } }),
  }));
  try {
    const lines = [...mounted.container.querySelectorAll("linesegments")];
    expect(lines).toHaveLength(cases.length);
    const painted = (row: number) => new three.Color(lines[row]!.querySelector("linebasicmaterial")!.getAttribute("color")!).getHexString();
    for (const [index, row] of cases.entries()) {
      const props = (lines[index] as unknown as Record<string, unknown>)[Object.keys(lines[index]!).find(name => name.startsWith("__reactProps$"))!] as { onPointerMove: (event: unknown) => void };
      act(() => { props.onPointerMove({ distance: 1, intersections: [], stopPropagation: () => {} }); });
      expect(cases.map((entry, at) => ({ id: entry.instance.id, color: painted(at) })), row.name).toEqual(
        cases.map(entry => ({ id: entry.instance.id, color: paint(row.expectedPaint!.includes(entry.instance.id) ? active.line : neutral.line) })),
      );
    }
    act(() => { lines[2]!.dispatchEvent(new MouseEvent("pointerout", { bubbles: true })); });
    expect(cases.map((_, at) => painted(at))).toEqual(cases.map(() => paint(neutral.line)));
  } finally {
    mounted.unmount();
  }
});

it("world context menus hide old actions while a newer selection request is pending", async () => {
  type Reply = Awaited<ReturnType<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>>;
  const pending: ((items: Reply) => void)[] = [];
  const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(() => new Promise<Reply>(resolve => pending.push(resolve)));
  const node = (id: string) => sceneNode(null, { selectionJson: JSON.stringify({ ids: [id], hoveredId: id }) }, undefined, request);
  const view = render(node("first"));
  try {
  const host = view.container.querySelector(".semio-world-3d-host")!;
  const click = () => host.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2, clientX: 150, clientY: 150 }));
  act(click);
  await act(async () => pending[0]!([{ id: "first", label: "First action", action: "deleteSelection" }]));
  expect(document.body.textContent).toContain("First action");
  view.rerender(node("second"));
  act(click);
  expect(request.mock.calls.map(([value]) => value.surface?.selection)).toEqual(["first", "second"].map((id) => [{ domain: "object", ids: [id] }]));
  expect(document.body.textContent).not.toContain("First action");
  await act(async () => pending[1]!([{ id: "second", label: "Second action", action: "deleteSelection" }]));
  expect(document.body.textContent).toContain("Second action");
  view.rerender(node("third"));
  act(click);
  view.rerender(node("fourth"));
  act(click);
  await act(async () => pending[3]!([{ id: "fourth", label: "Fourth action", action: "deleteSelection" }]));
  await act(async () => pending[2]!([{ id: "third", label: "Third action", action: "deleteSelection" }]));
  expect(document.body.textContent).toContain("Fourth action");
  expect(document.body.textContent).not.toContain("Third action");
  } finally { view.unmount(); }
});

it("clears the face hover of batched instances once the pointer is over a face that takes nothing", async () => {
  const fixture = (await import("../🧫️fixtures/🫥️face-hover.json")).default;
  const actions: { action: string; args?: Record<string, unknown> }[] = [];
  const mounted = render(sceneNode(null, {
    meshesJson: JSON.stringify([fixture.mesh]),
    instancesJson: JSON.stringify(Array.from({ length: WORLD_INSTANCE_BATCH_THRESHOLD + 1 }, (_, at) => ({ id: `quad-${at}`, meshId: fixture.mesh.id, position: [at * 2, 0, 0] }))),
    referencesJson: "[]",
    selectionJson: JSON.stringify({ ids: [], selectionMode: "face", targets: fixture.targets }),
  }, async (action) => void actions.push(action)));
  try {
    const surfaces = () => [...mounted.container.querySelectorAll("primitive")].map((element) => (element as unknown as Record<string, unknown>)[Object.keys(element).find((name) => name.startsWith("__reactProps$"))!] as { onPointerMove?: (event: unknown) => void }).filter((props) => props.onPointerMove);
    await vi.waitFor(async () => {
      await act(async () => runFrames());
      expect(surfaces().length).toBeGreaterThan(0);
    });
    const surface = surfaces()[0]!;
    const taken: number[] = [];
    for (const faceIndex of fixture.moves) await act(async () => surface.onPointerMove!({ instanceId: 0, faceIndex, stopPropagation: () => void taken.push(faceIndex) }));
    expect(taken).toEqual(fixture.taken);
    expect(actions.filter((entry) => entry.action === "setHover").map(({ args: { surfaceId, windowId, ...hover } = {} }) => hover)).toEqual(fixture.hovers);
  } finally {
    mounted.unmount();
  }
});


it("leaves viewer vortex markers inert while editor markers remain pickable", () => {
  const marker = { fullId: "part:grip", position: [0, 0, 0] as const };
  const noop = () => {};
  const props = { vortices: [marker], palette: { neutral: { lineColor: "#888888" } } as never, brushMode: false, onHover: noop, onVortexSelect: noop, onBrushPlace: noop, onVortexPointerArm: noop, onVortexPointerMove: noop, onVortexPointerUp: noop, onConnectDragHover: noop, onConnectDragDrop: noop };
  const hit = (interactive: boolean) => {
    const group = WorldVortexMarkers({ ...props, interactive }) as any;
    return group.props.children[0].props.children[0].props;
  };
  expect(hit(true).onPointerDown).toBeTypeOf("function");
  expect(hit(false).onPointerDown).toBeUndefined();
  expect(hit(false).onPointerOver).toBeUndefined();
});

it("marks the release a vortex marker answered, so the instance pick leaves that selection alone", () => {
  const noop = () => {};
  const props = { vortices: [{ fullId: "part:grip", position: [0, 0, 0] as const }], palette: { neutral: { lineColor: "#888888" } } as never, brushMode: false, interactive: true, onHover: noop, onVortexSelect: noop, onBrushPlace: noop, onVortexPointerArm: noop, onVortexPointerMove: noop, onVortexPointerUp: noop, onConnectDragHover: noop, onConnectDragDrop: noop };
  const nativeEvent = new Event("pointerup");
  (WorldVortexMarkers(props) as any).props.children[0].props.children[0].props.onPointerUp({ stopPropagation: noop, nativeEvent });
  expect(world3dMarkerReleases.has(nativeEvent)).toBe(true);
  expect(world3dMarkerReleases.has(new Event("pointerup"))).toBe(false);
});

it.each(selectionEscapeFixture)("$name gives Escape to the selected drawing", async (row) => {
  const actions: { action: string; args?: Record<string, unknown> }[] = [];
  const view = render(sceneNode(null, {
    domainId: "domainId" in row ? row.domainId : undefined,
    selectionJson: JSON.stringify({
      ids: "selected" in row ? [fixture.instances[0]!.id] : [],
      componentIds: "components" in row ? ["edge:1"] : [],
      engagementGesture: "running" in row,
      engagementCycle: "cycle" in row,
      interactive: !("passive" in row),
    }),
  }, async (action) => { actions.push(action); }));
  try {
    const world = view.container.querySelector<HTMLElement>(".semio-world-3d-host")!;
    const event = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true, ctrlKey: "modified" in row });
    world.focus();
    await act(async () => { world.dispatchEvent(event); });
    expect(actions.filter(action => action.action === "clearSelection" || action.action === "worldPick").map(action => action.action)).toEqual(row.expected ? [row.expected] : []);
    expect(event.defaultPrevented).toBe(row.expected !== null);
  } finally { view.unmount(); }
});

it.each(viewMenuFixture.cases)("adds the fit rows with their keys to the World context menu of $name", async ({ ids, focusEnabled }) => {
  const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(async () => [{ id: "app", label: "App action", action: "deleteSelection" }]);
  const view = render(sceneNode(null, { selectionJson: JSON.stringify({ ids }) }, undefined, request));
  try {
    const host = view.container.querySelector(".semio-world-3d-host")!;
    await act(async () => { host.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2, clientX: 150, clientY: 150 })); });
    const rows = () => [...document.body.querySelectorAll('[role="menuitem"]')];
    await vi.waitFor(() => expect(rows().length).toBeGreaterThan(0));
    for (const [label, shortcut] of viewMenuFixture.rows) expect(rows().some((row) => row.textContent!.includes(label!) && row.textContent!.includes(shortcut!.slice(-1)))).toBe(true);
    const focus = rows().find((row) => row.textContent!.includes("Focus selection"))!;
    expect(focus.getAttribute("aria-disabled") === "true" || focus.hasAttribute("data-disabled") || focus.hasAttribute("disabled")).toBe(!focusEnabled);
  } finally {
    view.unmount();
  }
});

it.each(markerMarqueeFixture.cases)("selects with a marquee: $name", async ({ domain, vortices, shift, expected }) => {
  const actions: { action: string; args?: Record<string, unknown> }[] = [];
  recorded.camera?.position.set(10, -10, 10);
  recorded.camera?.lookAt(0, 0, 0);
  recorded.camera?.updateMatrixWorld(true);
  const view = render(sceneNode(null, {
    domainId: domain, domainGranularityId: "object", referencesJson: "[]",
    instancesJson: JSON.stringify([{ id: "block", meshId: "none", position: [0, 0, 0] }]),
    meshesJson: "[]",
    vorticesJson: JSON.stringify(vortices),
    selectionJson: JSON.stringify({ ids: [], selectionMode: "mesh" }),
  }, async (action) => void actions.push(action)));
  try {
    const host = view.container.querySelector<HTMLElement>(".semio-world-3d-host")!;
    host.getBoundingClientRect = () => ({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 800, width: 800, height: 800, toJSON: () => ({}) });
    runFrames();
    const at = (type: string, clientX: number, clientY: number) => act(async () => { host.dispatchEvent(new MouseEvent(type, { bubbles: true, button: 0, clientX, clientY, shiftKey: shift })); });
    await at("pointerdown", 5, 5);
    await at("pointermove", 400, 400);
    await at("pointermove", 795, 795);
    await at("pointerup", 795, 795);
    const selections = actions.filter((action) => action.action === "interactionSelect");
    expect(selections).toHaveLength(1);
    expect(selections[0]!.args!.domainId).toBe(domain);
    expect(JSON.parse(String(selections[0]!.args!.targets))).toEqual(expected);
    expect(selections[0]!.args!.merge).toBe(shift ? "additive" : "replace");
  } finally {
    view.unmount();
  }
});

/** 🧲️ The DOM stands in for the instance layer's groups here; they are given the drawn three.js children a GLB leaves, with no inline mesh data. */
it("drags a marker over the drawn surface: press, move, Escape and release", async () => {
  const three = await import("three");
  const law = dragGestureFixture;
  const actions: { action: string; args?: Record<string, unknown> }[] = [];
  recorded.camera?.position.set(10, -10, 10);
  recorded.camera?.lookAt(0, 0, 0);
  recorded.camera?.updateMatrixWorld(true);
  const view = render(sceneNode(null, {
    domainId: "vortex", domainGranularityId: "surface", referencesJson: "[]", meshesJson: "[]",
    instancesJson: JSON.stringify([{ id: law.surface.objectId, meshId: "drawn-only", position: [0, 0, 0] }]),
    vorticesJson: JSON.stringify([law.marker]),
    selectionJson: JSON.stringify({ ids: [], selectionMode: "mesh" }),
  }, async (action) => void actions.push(action)));
  try {
    const host = view.container.querySelector<HTMLElement>(".semio-world-3d-host")!;
    host.getBoundingClientRect = () => ({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 800, width: 800, height: 800, toJSON: () => ({}) });
    runFrames();
    const geometry = new three.BufferGeometry().setAttribute("position", new three.Float32BufferAttribute(law.surface.positions, 3));
    geometry.setIndex(law.surface.indices);
    const instance = new three.Group();
    instance.userData = { world3dInstanceRoot: true, world3dInstanceId: law.surface.objectId };
    instance.add(new three.Mesh(geometry, new three.MeshBasicMaterial({ side: three.DoubleSide })));
    instance.updateMatrixWorld(true);
    for (const element of view.container.querySelectorAll("group")) {
      Object.defineProperties(element, { updateWorldMatrix: { configurable: true, value: () => {} }, visible: { configurable: true, value: true }, userData: { configurable: true, value: {} }, children: { configurable: true, value: [instance] } });
    }
    const marker = () => [...view.container.querySelectorAll("mesh")].map((element) => (element as unknown as Record<string, unknown>)[Object.keys(element).find((name) => name.startsWith("__reactProps$"))!] as { onPointerDown?: (event: unknown) => void; position?: number[] }).find((props) => props.onPointerDown && props.position)!;
    const pointer = (target: EventTarget, type: string, [clientX, clientY]: number[]) => {
      const event = new MouseEvent(type, { bubbles: true, button: 0, clientX, clientY });
      Object.defineProperty(event, "pointerId", { value: 7 });
      target.dispatchEvent(event);
    };
    const press = async () => act(async () => {
      marker().onPointerDown!({ stopPropagation: () => {}, button: 0, pointerId: 7, clientX: law.press[0], clientY: law.press[1] });
      pointer(host, "pointerdown", law.press);
    });
    const moved = () => vi.waitFor(async () => {
      await act(async () => { await new Promise((resolve) => setTimeout(resolve, 20)); });
      expect(marker().position![2]).toBeCloseTo(0, 6);
    });

    await press();
    await act(async () => pointer(window, "pointermove", law.move));
    await moved();
    const shown = marker().position!;
    const ray = new three.Raycaster();
    ray.setFromCamera(new three.Vector2((law.move[0]! / 800) * 2 - 1, -((law.move[1]! / 800) * 2 - 1)), recorded.camera!);
    const expected = ray.intersectObject(instance, true)[0]!.point.toArray();
    expected.forEach((value, at) => expect(shown[at]).toBeCloseTo(value, 6));
    await act(async () => { window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true })); });
    expect(marker().position).toEqual(law.marker.position);
    await act(async () => { pointer(window, "pointerup", law.move); pointer(host, "pointerup", law.move); });
    expect(actions.filter((action) => action.action === law.marker.surfaceDropAction || action.action === "interactionSelect")).toEqual([]);

    await press();
    await act(async () => pointer(window, "pointermove", law.move));
    await moved();
    await act(async () => { pointer(host, "pointerup", law.move); pointer(window, "pointerup", law.move); });
    await vi.waitFor(() => expect(actions.filter((action) => action.action === law.marker.surfaceDropAction)).toHaveLength(1));
    const drop = actions.find((action) => action.action === law.marker.surfaceDropAction)!.args!;
    expect(drop.id).toBe(law.marker.interactionId);
    expect(drop.objectId).toBe(law.surface.objectId);
    expected.forEach((value, at) => expect((drop.position as number[])[at]).toBeCloseTo(value, 6));
    expect(drop.normal).toEqual([0, 0, 1]);
    expect(actions.some((action) => action.action === "interactionSelect")).toBe(false);
  } finally {
    view.unmount();
  }
});

/** 🖌️ The drawn mesh is all the pane has of the part, as with a GLB: no inline mesh data reaches the host. */
it("previews, places and leaves with the surface brush on a drawn surface", async () => {
  const three = await import("three");
  const law = surfaceBrushFixture;
  const actions: { action: string; args?: Record<string, unknown> }[] = [];
  recorded.camera?.position.set(10, -10, 10);
  recorded.camera?.lookAt(0, 0, 0);
  recorded.camera?.updateMatrixWorld(true);
  const view = render(sceneNode(null, {
    domainId: "vortex", domainGranularityId: "surface", referencesJson: "[]", meshesJson: "[]", vorticesJson: "[]",
    instancesJson: JSON.stringify([{ id: law.surface.objectId, meshId: "drawn-only", position: [0, 0, 0] }]),
    selectionJson: JSON.stringify({ ids: [], selectionMode: "mesh" }),
    interactionJson: JSON.stringify({ activeUtility: "surfaceBrush" }),
  }, async (action) => void actions.push(action)));
  try {
    const host = view.container.querySelector<HTMLElement>(".semio-world-3d-host")!;
    host.getBoundingClientRect = () => ({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 800, width: 800, height: 800, toJSON: () => ({}) });
    runFrames();
    const geometry = new three.BufferGeometry().setAttribute("position", new three.Float32BufferAttribute(law.surface.positions, 3));
    geometry.setIndex(law.surface.indices);
    const instance = new three.Group();
    instance.userData = { world3dInstanceRoot: true, world3dInstanceId: law.surface.objectId };
    instance.add(new three.Mesh(geometry, new three.MeshBasicMaterial({ side: three.DoubleSide })));
    instance.updateMatrixWorld(true);
    for (const element of view.container.querySelectorAll("group")) {
      Object.defineProperties(element, { updateWorldMatrix: { configurable: true, value: () => {} }, visible: { configurable: true, value: true }, userData: { configurable: true, value: {} }, children: { configurable: true, value: [instance] } });
    }
    const wrapper = document.createElement("div");
    wrapper.style.cssText = "width:100%;height:100%;touch-action:none";
    const inner = wrapper.appendChild(document.createElement("div"));
    const canvas = inner.appendChild(document.createElement("canvas"));
    canvas.dataset.engine = "three.js";
    canvas.style.pointerEvents = "none";
    host.prepend(wrapper);
    const overlay = host.appendChild(document.createElement("div"));
    const button = overlay.appendChild(document.createElement("button"));
    const pointer = (type: string, [clientX, clientY]: number[], target: Element = wrapper) => act(async () => {
      const event = new MouseEvent(type, { bubbles: true, button: 0, clientX, clientY, relatedTarget: type === "pointerout" ? document.body : null });
      Object.defineProperty(event, "pointerId", { value: 3 });
      target.dispatchEvent(event);
    });
    const settle = () => act(async () => { await new Promise((resolve) => setTimeout(resolve, 60)); });
    const surfaceActions = () => actions.filter((action) => action.action.startsWith("worldSurface"));
    const expected = ([x, y]: number[]) => {
      const ray = new three.Raycaster();
      ray.setFromCamera(new three.Vector2((x! / 800) * 2 - 1, -((y! / 800) * 2 - 1)), recorded.camera!);
      return ray.intersectObject(instance, true)[0]?.point.toArray();
    };
    const lands = (action: { args?: Record<string, unknown> }, at: number[]) => {
      expect(action.args!.objectId).toBe(law.surface.objectId);
      expect(action.args!.normal).toEqual(law.normal);
      expect(action.args!.windowId).toBe("trace-window:1");
      expected(at)!.forEach((value, axis) => expect((action.args!.position as number[])[axis]).toBeCloseTo(value, 6));
    };
    const refusal = () => view.container.querySelector('[data-slot="surface-brush-refusal"]')!.textContent;
    expect(expected(law.empty)).toBeUndefined();

    for (const control of [overlay, button]) {
      await pointer("pointermove", law.hover, control);
      await pointer("pointerdown", law.place, control);
      await pointer("pointerup", law.place, control);
    }
    await settle();
    expect(surfaceActions()).toEqual([]);

    await pointer("pointermove", law.hover);
    await vi.waitFor(async () => { await settle(); expect(surfaceActions()).toHaveLength(1); });
    expect(surfaceActions()[0]!.action).toBe("worldSurfaceHover");
    lands(surfaceActions()[0]!, law.hover);

    await pointer("pointermove", law.empty);
    await settle();
    await pointer("pointermove", law.empty);
    await settle();
    expect(surfaceActions().slice(1).map((action) => action.action)).toEqual(["worldSurfaceLeave"]);

    actions.length = 0;
    await pointer("pointerdown", law.place);
    await pointer("pointerup", law.place);
    await settle();
    expect(surfaceActions().map((action) => action.action)).toEqual(["worldSurfacePlace"]);
    lands(surfaceActions()[0]!, law.place);
    expect(refusal()).toBe("");

    actions.length = 0;
    await pointer("pointerdown", law.place);
    await pointer("pointerup", law.drag);
    await settle();
    expect(surfaceActions()).toEqual([]);

    await pointer("pointerdown", law.empty);
    await pointer("pointerup", law.empty);
    await settle();
    expect(surfaceActions()).toEqual([]);
    for (const text of [law.noSurface.en, law.noSurface.de]) expect(refusal()).toContain(text);

    await pointer("pointermove", law.hover);
    await vi.waitFor(async () => { await settle(); expect(surfaceActions()).toHaveLength(1); });
    expect(refusal()).toBe("");
    await pointer("pointerout", law.hover);
    await settle();
    expect(surfaceActions().map((action) => action.action)).toEqual(["worldSurfaceHover", "worldSurfaceLeave"]);
    expect(actions.some((action) => action.action === "interactionSelect")).toBe(false);
  } finally {
    view.unmount();
  }
});

/** 🎨️ Kind colours reach the marker material in a spelling three.js reads; selection and hover also differ in size. */
it("draws markers in their kind colour and enlarges the selected and hovered ones", async () => {
  const three = await import("three");
  const law = markerLookFixture;
  for (const { authored, hex } of law.colors) expect(new three.Color(worldMarkerColorV1(authored)).getHexString()).toBe(hex);
  const view = render(sceneNode(null, {
    referencesJson: "[]",
    vorticesJson: JSON.stringify(law.markers.map((marker, index) => ({ ...marker, objectId: "part", vortexKind: "k", color: law.colors[0]!.authored, position: [index * 2, 0, 0], direction: [0, 0, 1], radius: 0.3 }))),
  }));
  try {
    runFrames();
    const props = (element: Element) => (element as unknown as Record<string, unknown>)[Object.keys(element).find((name) => name.startsWith("__reactProps$"))!] as Record<string, unknown>;
    const radii = [...view.container.querySelectorAll("spheregeometry")].map((element) => (props(element).args as number[])[0]!);
    const points = radii.filter((_, index) => index % 2 === 1);
    law.markers.forEach((marker, index) => expect(points[index]! / points[0]!).toBeCloseTo(marker.scale, 6));
    const colors = [...view.container.querySelectorAll("meshstandardmaterial")].map((element) => props(element).color);
    expect(colors).toContain(worldMarkerColorV1(law.colors[0]!.authored));
    expect(colors).not.toContain(law.colors[0]!.authored);
  } finally {
    view.unmount();
  }
});

/** 🖱️ Right click, long press and the menu key take the same item a left click takes: a marker before the part under it. */
it.each(itemMenuFixture.cases)("context menu of $name", async (row) => {
  const law = itemMenuFixture;
  const three = await import("three");
  const scene = law.scenes[row.scene]!;
  const actions: { action: string; args?: Record<string, unknown> }[] = [];
  const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(async () => [{ id: "duplicate", label: "Duplicate", action: "duplicateSelection" }]);
  recorded.camera?.position.set(10, -10, 10);
  recorded.camera?.lookAt(0, 0, 0);
  recorded.camera?.updateMatrixWorld(true);
  const view = render(sceneNode(null, {
    ...(scene.domain ? { domainId: scene.domain } : {}), domainGranularityId: scene.granularity, referencesJson: "[]",
    meshesJson: JSON.stringify([{ id: "slab", data: { positions: law.slab.positions, indices: law.slab.indices } }]),
    instancesJson: JSON.stringify([{ id: law.slab.id, meshId: "slab", position: [0, 0, 0], interactionId: law.slab.interactionId, interactionGranularityId: law.slab.interactionGranularityId }]),
    vorticesJson: JSON.stringify(scene.markers.map((marker) => ({ fullId: marker.fullId, objectId: law.slab.id, vortexKind: "k", interactionId: marker.id, interactionGranularityId: scene.granularity, position: marker.position, direction: [0, 0, 1], radius: 0.3 }))),
    selectionJson: JSON.stringify({ ids: row.selected }),
    interactionJson: JSON.stringify({ activeUtility: "select", ...(row.hit || !scene.domain ? {} : { hoveredVortexFullId: "r0:stale" }) }),
  }, async (action) => void actions.push(action), request));
  try {
    const host = view.container.querySelector<HTMLElement>(".semio-world-3d-host")!;
    host.getBoundingClientRect = () => ({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 800, width: 800, height: 800, toJSON: () => ({}) });
    runFrames();
    const projected = new three.Vector3(...(row.at as [number, number, number])).project(recorded.camera!);
    const [clientX, clientY] = [(projected.x * 0.5 + 0.5) * 800, (-projected.y * 0.5 + 0.5) * 800];
    await act(async () => { host.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2, clientX, clientY })); });
    await vi.waitFor(() => expect(request).toHaveBeenCalledTimes(1));
    const picks = actions.filter((action) => action.action === "interactionSelect" || action.action === "clearSelection");
    expect(picks.map((action) => action.action)).toEqual(row.action ? [row.action] : []);
    const surface = request.mock.calls[0]![0].surface!;
    expect(surface.hits).toEqual(row.hit ? [{ domain: row.hit[0], id: row.hit[1] }] : []);
    expect(surface.selection?.flatMap((group) => group.ids) ?? []).toEqual(row.held);
  } finally {
    view.unmount();
  }
});

it("context menu of the menu key and of a long press follows the same rule", async () => {
  const law = itemMenuFixture;
  const three = await import("three");
  const scene = law.scenes[0]!;
  const actions: { action: string }[] = [];
  const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(async () => [{ id: "duplicate", label: "Duplicate", action: "duplicateSelection" }]);
  recorded.camera?.position.set(10, -10, 10);
  recorded.camera?.lookAt(0, 0, 0);
  recorded.camera?.updateMatrixWorld(true);
  const view = render(sceneNode(null, {
    domainId: scene.domain, domainGranularityId: scene.granularity, referencesJson: "[]", meshesJson: "[]", instancesJson: "[]",
    vorticesJson: JSON.stringify(scene.markers.map((marker) => ({ fullId: marker.fullId, objectId: law.slab.id, vortexKind: "k", interactionId: marker.id, position: marker.position, direction: [0, 0, 1], radius: 0.3 }))),
    selectionJson: JSON.stringify({ ids: ["vortex:v1"] }),
    interactionJson: JSON.stringify({ activeUtility: "select", hoveredVortexFullId: scene.markers[0]!.fullId }),
  }, async (action) => void actions.push(action), request));
  try {
    const host = view.container.querySelector<HTMLElement>(".semio-world-3d-host")!;
    host.getBoundingClientRect = () => ({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 800, width: 800, height: 800, toJSON: () => ({}) });
    runFrames();
    await act(async () => { host.dispatchEvent(new KeyboardEvent("keydown", { key: "ContextMenu", bubbles: true, cancelable: true })); });
    await vi.waitFor(() => expect(request).toHaveBeenCalledTimes(1));
    expect(request.mock.calls[0]![0].surface!.hits).toEqual([]);
    expect(request.mock.calls[0]![0].surface!.selection?.flatMap((group) => group.ids) ?? []).toEqual(["vortex:v1"]);
    const projected = new three.Vector3(...(scene.markers[0]!.position as [number, number, number])).project(recorded.camera!);
    const touch = new MouseEvent("pointerdown", { bubbles: true, button: 0, clientX: (projected.x * 0.5 + 0.5) * 800, clientY: (-projected.y * 0.5 + 0.5) * 800 });
    Object.defineProperties(touch, { pointerType: { value: "touch" }, pointerId: { value: 9 }, isPrimary: { value: true } });
    await act(async () => { host.dispatchEvent(touch); await new Promise((resolve) => setTimeout(resolve, 700)); });
    await vi.waitFor(() => expect(request).toHaveBeenCalledTimes(2));
    expect(request.mock.calls[1]![0].surface!.hits).toEqual([{ domain: "vortex", id: scene.markers[0]!.id }]);
    expect(actions.some((action) => action.action === "openVortexSuggestions")).toBe(false);
  } finally {
    view.unmount();
  }
});

type ElementProps = { onPointerDown?: (event: unknown) => void; position?: unknown; userData?: Record<string, unknown>; raycast?: unknown };
const elementProps = (element: Element) => (element as unknown as Record<string, unknown>)[Object.keys(element).find((name) => name.startsWith("__reactProps$"))!] as ElementProps;

/** 🧱️ A block pane with its slab and two connection points, both selected. */
function mountItemScene(domain: string, actions: { action: string; args?: Record<string, unknown> }[], world: Record<string, unknown> = {}) {
  const law = menuOrderFixture;
  recorded.camera?.position.set(10, -10, 10);
  recorded.camera?.lookAt(0, 0, 0);
  recorded.camera?.updateMatrixWorld(true);
  const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(async () => [{ id: "duplicate", label: "Duplicate", action: "duplicateSelection" }]);
  const view = render(sceneNode(null, {
    domainId: domain, domainGranularityId: domain, referencesJson: "[]",
    meshesJson: JSON.stringify([{ id: "slab", data: law.slab }]),
    instancesJson: JSON.stringify([{ id: "r0", meshId: "slab", position: [0, 0, 0], interactionId: "surface:r0", interactionGranularityId: "surface" }]),
    vorticesJson: JSON.stringify([law.marker, law.other].map((position, index) => ({ fullId: `r0:v${index}`, objectId: "r0", vortexKind: "k", interactionId: `${domain}:v${index}`, interactionGranularityId: domain, position, direction: [0, 0, 1], radius: 0.3 }))),
    selectionJson: JSON.stringify({ ids: [`${domain}:v0`, `${domain}:v1`] }),
    interactionJson: JSON.stringify({ activeUtility: "select" }),
    ...world,
  }, async (action) => void actions.push(action), request));
  const host = view.container.querySelector<HTMLElement>(".semio-world-3d-host")!;
  host.getBoundingClientRect = () => ({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 800, width: 800, height: 800, toJSON: () => ({}) });
  runFrames();
  return { view, host, request };
}

async function screenPoint(point: readonly number[]): Promise<{ clientX: number; clientY: number }> {
  const three = await import("three");
  const projected = new three.Vector3(point[0], point[1], point[2]).project(recorded.camera!);
  return { clientX: (projected.x * 0.5 + 0.5) * 800, clientY: (-projected.y * 0.5 + 0.5) * 800 };
}

function raise(target: EventTarget, type: string, at: { clientX: number; clientY: number }, init: { button?: number; detail?: number; pointerType?: string } = {}): void {
  const event = new MouseEvent(type, { bubbles: true, cancelable: true, button: init.button ?? 0, detail: init.detail ?? 1, ...at });
  if (type.startsWith("pointer")) Object.defineProperties(event, { pointerType: { value: init.pointerType ?? "mouse" }, pointerId: { value: 11 }, isPrimary: { value: true } });
  target.dispatchEvent(event);
}

/** 🖱️ A press reaches every object on its ray, nearest first, until one stops it; a part that takes it must not take a marker's. */
it.each(menuOrderFixture.secondaryPresses)("menu event order: $name", async (row) => {
  const actions: { action: string; args?: Record<string, unknown> }[] = [];
  const { view, host } = mountItemScene("vortex", actions, { meshesJson: "[]" });
  try {
    const meshes = [...view.container.querySelectorAll("mesh")].map(elementProps);
    const marker = meshes.find((props) => props.onPointerDown && props.userData?.world3dMarkerPress === true)!;
    const part = meshes.find((props) => props.onPointerDown && props.raycast && props.userData?.world3dMarkerPress === undefined)!;
    expect([Boolean(marker), Boolean(part)]).toEqual([true, true]);
    const at = await screenPoint(menuOrderFixture.marker);
    await act(async () => {
      let stopped = false;
      const event = { button: row.button, nativeEvent: { button: row.button }, shiftKey: false, ctrlKey: false, metaKey: false, pointerId: 11, ...at, stopPropagation: () => void (stopped = true), intersections: row.order.map((name) => ({ object: { userData: name === "marker" ? { world3dMarkerPress: true } : {} } })) };
      for (const name of row.order) if (!stopped) (name === "marker" ? marker : part).onPointerDown!(event);
      raise(host, "pointerdown", at, { button: row.button });
      if (row.button === 2) raise(host, "contextmenu", at, { button: 2 });
      raise(row.button === 2 ? host : window, "pointerup", at, { button: row.button });
    });
    await act(async () => { await new Promise((resolve) => setTimeout(resolve, 50)); });
    const picks = actions.filter((action) => action.action === "interactionSelect" || action.action === "clearSelection").map((action) => String(action.args?.targets));
    expect(picks.filter((targets) => targets.includes("surface:r0"))).toEqual([]);
    if (row.button === 2) expect(picks).toEqual([]);
  } finally {
    view.unmount();
  }
});

/** 👆️ The release of a long press raises a click where the finger lifts; only a press that begins on the open menu chooses a row. */
it.each(menuOrderFixture.longPresses)("menu event order: the release of a long press on $name runs nothing", async (row) => {
  const actions: { action: string; args?: Record<string, unknown> }[] = [];
  const { view, host, request } = mountItemScene(row.domain, actions, { selectionJson: JSON.stringify({ ids: [] }) });
  try {
    const at = await screenPoint(row.at === "marker" ? menuOrderFixture.marker : menuOrderFixture.empty);
    const chosen = () => actions.filter((action) => action.action === "duplicateSelection");
    const item = () => [...document.body.querySelectorAll<HTMLElement>('[role="menuitem"]')].find((element) => element.textContent!.includes("Duplicate"))!;
    await act(async () => { raise(host, "pointerdown", at, { pointerType: "touch" }); await new Promise((resolve) => setTimeout(resolve, 700)); });
    await vi.waitFor(() => expect(item()).toBeDefined());
    expect(request).toHaveBeenCalledTimes(1);
    expect(Number.parseFloat(item().closest<HTMLElement>('[style*="fixed"]')!.style.left)).toBeGreaterThanOrEqual(at.clientX + 24);
    await act(async () => {
      raise(host, "pointerup", at, { pointerType: "touch" });
      for (const type of ["mousedown", "mouseup", "click"]) raise(item(), type, at);
    });
    expect(chosen()).toEqual([]);
    expect(item()).toBeDefined();
    await act(async () => {
      raise(item(), "pointerdown", at, { pointerType: "touch" });
      raise(item(), "pointerup", at, { pointerType: "touch" });
      for (const type of ["mousedown", "mouseup", "click"]) raise(item(), type, at);
    });
    expect(chosen()).toHaveLength(1);
  } finally {
    view.unmount();
  }
});

it("menu event order: a right button held over the opened menu and released chooses nothing", async () => {
  const actions: { action: string }[] = [];
  const { view, host } = mountItemScene("vortex", actions);
  try {
    const at = await screenPoint(menuOrderFixture.marker);
    await act(async () => { raise(host, "pointerdown", at, { button: 2 }); raise(host, "contextmenu", at, { button: 2 }); });
    const item = () => [...document.body.querySelectorAll<HTMLElement>('[role="menuitem"]')].find((element) => element.textContent!.includes("Duplicate"))!;
    await vi.waitFor(() => expect(item()).toBeDefined());
    await act(async () => { raise(item(), "pointerup", at, { button: 2 }); raise(item(), "click", at); });
    expect(actions.filter((action) => action.action === "duplicateSelection")).toEqual([]);
  } finally {
    view.unmount();
  }
});

it("menu event order: the menu key after hovering a connection point opens the selection's menu", async () => {
  const actions: { action: string }[] = [];
  const { view, host, request } = mountItemScene("vortex", actions, { interactionJson: JSON.stringify({ activeUtility: "select", hoveredVortexFullId: "vortex:v0" }) });
  try {
    await act(async () => { host.dispatchEvent(new KeyboardEvent("keydown", { key: "F10", shiftKey: true, bubbles: true, cancelable: true })); });
    await act(async () => { await new Promise((resolve) => setTimeout(resolve, 50)); });
    expect(actions.filter((action) => action.action === "openVortexSuggestions")).toEqual([]);
    await vi.waitFor(() => expect(request).toHaveBeenCalledTimes(1));
    expect(request.mock.calls[0]![0].surface!.selection?.flatMap((group) => group.ids) ?? []).toEqual(["vortex:v0", "vortex:v1"]);
  } finally {
    view.unmount();
  }
});

/** 🖱️ Ctrl with the primary button on a connection point: on Apple platforms exactly a right click, elsewhere a toggle. */
it.each(contextPressFixture.panes)("menu event order: ctrl click on a $domain marker on $platform", async (row) => {
  const { platform: operatingSystem } = row;
  if (operatingSystem !== "MacIntel" && operatingSystem !== "Win32" && operatingSystem !== "Linux x86_64") {
    throw new Error(`Unsupported fixture platform ${operatingSystem}`);
  }
  const platform = vi.spyOn(navigator, "platform", "get").mockReturnValue(operatingSystem);
  const actions: { action: string; args?: Record<string, unknown> }[] = [];
  const law = menuOrderFixture;
  const { view, host, request } = mountItemScene(row.domain, actions, {
    meshesJson: "[]",
    vorticesJson: JSON.stringify([law.marker, law.other].map((position, index) => ({ fullId: `r0:v${index}`, objectId: "r0", vortexKind: "k", interactionId: `${row.domain}:v${index}`, interactionGranularityId: row.domain, position, direction: [0, 0, 1], radius: 0.3 }))),
  });
  try {
    const meshes = [...view.container.querySelectorAll("mesh")].map(elementProps);
    const marker = meshes.find((props) => props.onPointerDown && props.userData?.world3dMarkerPress === true)!;
    const part = meshes.find((props) => props.onPointerDown && props.raycast && props.userData?.world3dMarkerPress === undefined)!;
    const at = await screenPoint(law.marker);
    const ctrl = (target: EventTarget, type: string) => {
      const event = new MouseEvent(type, { bubbles: true, cancelable: true, button: 0, ctrlKey: true, detail: 1, ...at });
      Object.defineProperties(event, { pointerType: { value: "mouse" }, pointerId: { value: 11 }, isPrimary: { value: true } });
      target.dispatchEvent(event);
    };
    await act(async () => {
      let stopped = false;
      const press = { button: 0, ctrlKey: true, shiftKey: false, metaKey: false, pointerId: 11, ...at, nativeEvent: { button: 0, ctrlKey: true }, stopPropagation: () => void (stopped = true), intersections: [{ object: { userData: { world3dMarkerPress: true } } }, { object: { userData: {} } }] };
      marker.onPointerDown!(press);
      if (!stopped) part.onPointerDown!(press);
      ctrl(host, "pointerdown");
      if (!row.ctrlModifies) ctrl(host, "contextmenu");
      (marker as unknown as { onPointerUp: (event: unknown) => void }).onPointerUp(press);
      ctrl(host, "pointerup");
    });
    await act(async () => { await new Promise((resolve) => setTimeout(resolve, 60)); });
    const picks = actions.filter((action) => action.action === "interactionSelect" || action.action === "clearSelection");
    if (row.ctrlModifies) {
      expect(picks.map((action) => [action.args!.targets, action.args!.merge === "replace"])).toEqual([[JSON.stringify([{ granularity: row.domain, id: `${row.domain}:v0` }]), false]]);
      expect(request).not.toHaveBeenCalled();
    } else {
      expect(picks).toEqual([]);
      expect(request).toHaveBeenCalledTimes(1);
      expect(request.mock.calls[0]![0].surface!.selection?.flatMap((group) => group.ids) ?? []).toEqual([`${row.domain}:v0`, `${row.domain}:v1`]);
    }
  } finally {
    view.unmount();
    platform.mockRestore();
  }
});

/** ⌨️ A long press leaves focus in its menu: the compatibility mouse events of the release must not take it, so Escape closes and focus returns. */
it("menu event order: escape closes the menu a long press opened", async () => {
  const actions: { action: string }[] = [];
  const { view, host } = mountItemScene("vortex", actions);
  try {
    const at = await screenPoint(menuOrderFixture.marker);
    host.focus();
    await act(async () => { raise(host, "pointerdown", at, { pointerType: "touch" }); await new Promise((resolve) => setTimeout(resolve, 700)); });
    const menu = () => document.body.querySelector<HTMLElement>('[role="menu"]');
    await vi.waitFor(() => expect(menu()).not.toBeNull());
    await vi.waitFor(() => expect(menu()!.contains(document.activeElement) || menu() === document.activeElement).toBe(true));
    await act(async () => {
      raise(host, "pointerup", at, { pointerType: "touch" });
      const down = new MouseEvent("mousedown", { bubbles: true, cancelable: true, button: 0, ...at });
      if (host.dispatchEvent(down)) host.focus();
      for (const type of ["mouseup", "click"]) raise(host, type, at);
    });
    await act(async () => { (document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true })); });
    await vi.waitFor(() => expect(menu()).toBeNull());
    expect(document.activeElement).toBe(host);
  } finally {
    view.unmount();
  }
});

it("shows focusing once when the app offers it itself", async () => {
  const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(async () => [{ id: "focus", label: "Focus selection", action: "focusSelection" }]);
  const view = render(sceneNode(null, { selectionJson: JSON.stringify({ ids: ["vortex:v1"] }) }, undefined, request));
  try {
    const host = view.container.querySelector(".semio-world-3d-host")!;
    await act(async () => { host.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2, clientX: 150, clientY: 150 })); });
    const rows = () => [...document.body.querySelectorAll('[role="menuitem"]')].map((row) => row.textContent!);
    await vi.waitFor(() => expect(rows().length).toBeGreaterThan(0));
    expect(rows().filter((text) => text.includes("Focus selection"))).toHaveLength(1);
    expect(rows().some((text) => text.includes("Fit view"))).toBe(true);
  } finally {
    view.unmount();
  }
});
