/** 🖱️ The gesture→action law of a domain-bound `World3dHost`, mounted for real in jsdom.
 *
 * 🧫️ Every expectation is read from `🌐️World3dHost/🧫️fixtures/🖱️pointer-gestures.json`, the same file the
 * language-neutral Node oracle (`world3dPointerGestureOracle`, `🔮️oracles/🖱️world3d-gestures-and-selection`) re-derives
 * independently — so the law lives in the fixture and neither implementation can drift alone.
 *
 * 🧯️ Ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️audit-hover-selection-2026-09-12.md` §5.3 item 1: the
 * 6.4k-line host had zero interactive coverage — only pure-function unit tests of the arg builders and two
 * `renderToStaticMarkup` snapshots. Nothing proved a pick reaches `interactionSelect`, a move reaches
 * `interactionHover`, a background click clears, a completed orbit debounces into exactly one `setCamera`,
 * or a marquee release replaces with the deduplicated topology targets.
 *
 * 🎭️ Only the WebGL seam is replaced: `@react-three/fiber`'s three hooks hand out a real (renderer-free)
 * `PerspectiveCamera` so the host's own projection math is the real one, and `@semio-tech/framework/infinite/world/r3f`'s
 * `WorldCanvas`/`WorldOrbitGated` become DOM stand-ins that expose the two callbacks a real canvas would
 * call (`onPointerMissed`, `onCamera`). Every handler under test is the host's own.
 */
import { Blob as NodeBlob } from "node:buffer";
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createElement, type ComponentProps, type ReactNode } from "react";
import { Group, Mesh, PerspectiveCamera, Scene, Vector2, Vector3 } from "three";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import fixture from "../../🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🖱️pointer-gestures.json" with { type: "json" };
import relocate from "../../🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🚚️relocate-gesture.json" with { type: "json" };
import { createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import pointerOwners from "../🧫️fixtures/🪪️scene-pointer-owner/🔣️.json" with { type: "json" };
import cataloguePlacement from "../../🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🗂️catalogue-placement.json" with { type: "json" };
import orbitSelection from "./orbit-selection.json" with { type: "json" };
import interruptions from "./selection-interruptions.json" with { type: "json" };
import focusOwnership from "./focus-ownership.json" with { type: "json" };
import hoverTargets from "../../🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🎯️hover-targets.json";
import { interactionMergeModesFixture as mergeModes } from "@semio-tech/framework-interaction/testing/fixtures";
import type { MergeMode } from "@semio-tech/framework-interaction";
import identity from "../../🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🪪️world-surface-identity.json" with { type: "json" };
import instanceTitles from "../../🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/🌐️instance-title/🔣️.json" with { type: "json" };
import { worldProjectionDefaults, type WorldProjectionSpec } from "@semio-tech/infinite-world-r3f";

type Vector3Tuple = readonly [number, number, number];
type CameraPose = { readonly position: Vector3Tuple; readonly target: Vector3Tuple; readonly zoom: number };
type Dispatched = { readonly controllerId: string; readonly action: string; readonly args: Record<string, unknown> };
type Gesture = (typeof fixture)["gestures"][number];

/** 📐️ A fixture camera array as the exact 3-tuple a canvas reports. */
function vector3(values: readonly number[]): Vector3Tuple {
  if (values.length !== 3) throw new Error(`fixture vector has ${values.length} components, expected 3`);
  return [values[0]!, values[1]!, values[2]!];
}

/** 📍️ Projects an authored world point into the mounted host's offset viewport using Three. */
function fixturePointerProjection() {
  const camera = new PerspectiveCamera(fixture.scene.camera.fov, fixture.viewport.width / fixture.viewport.height, 0.1, 1000);
  camera.up.set(0, 0, 1);
  camera.position.set(...vector3(fixture.scene.camera.position));
  camera.lookAt(...vector3(fixture.scene.camera.target));
  camera.updateMatrixWorld();
  return (point: readonly number[]) => {
    const ndc = new Vector3(...vector3(point)).project(camera);
    return {
      pointerId: 1, button: 0,
      clientX: fixture.viewport.left + (ndc.x + 1) * fixture.viewport.width / 2,
      clientY: fixture.viewport.top + (1 - ndc.y) * fixture.viewport.height / 2,
    };
  };
}

/** 🧭️ A fixture camera as the pose a real gizmo snap reports, carrying the projection spec it resolved to. */
function gizmoPose(camera: { readonly position: readonly number[]; readonly target: readonly number[]; readonly zoom: number }, projectionSpec: WorldProjectionSpec): CameraPose & { projectionSpec: WorldProjectionSpec } {
  return { ...camera, position: vector3(camera.position), target: vector3(camera.target), projectionSpec };
}

/** 🎛️ The two canvas-owned callbacks a real `WorldCanvas`/`WorldOrbitGated` would invoke — captured on
 * render so a test can play a background click or a completed orbit without a WebGL context. */
const seams: { resetCamera: (() => void) | null; onPointerMissed: ((event: MouseEvent) => void) | null; onCamera: ((camera: CameraPose) => void) | null; onGizmo: ((camera: CameraPose & { projectionSpec: WorldProjectionSpec }) => void) | null; onPendingProjectionClear: (() => void) | null; externalPendingProjection: WorldProjectionSpec | null; projectionSpec: WorldProjectionSpec | null; rigState: (CameraPose & { readonly fov: number; readonly projection: string; readonly projectionSpec?: WorldProjectionSpec }) | null } = { resetCamera: null, onPointerMissed: null, onCamera: null, onGizmo: null, onPendingProjectionClear: null, externalPendingProjection: null, projectionSpec: null, rigState: null };
let canvasRenders = 0;
let pictureView: WorldPictureView | null = null;
const downloads = vi.hoisted(() => ({ picture: vi.fn() }));
type InstanceLayer = typeof import("../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🟦️.tsx")["WorldInstancesLayer"];
type InstanceLayerProps = ComponentProps<InstanceLayer>;
const faceGesture = vi.hoisted(() => ({ start: null as InstanceLayerProps["onFaceDragStart"] | null }));

vi.mock("../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🟦️.tsx", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🟦️.tsx")>();
  return {
    ...actual,
    WorldInstancesLayer: (props: InstanceLayerProps) => {
      faceGesture.start = props.onFaceDragStart;
      return createElement(actual.WorldInstancesLayer, props);
    },
  };
});


vi.mock("../../🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts", async (original) => ({
  ...(await original<object>()),
  downloadMediaExportBytes: downloads.picture,
}));

vi.mock("../../🧱️elements/🌐️World3dHost/🌤️view-environment/🟦️.ts", async (importOriginal) => ({
  ...await importOriginal<typeof import("../../🧱️elements/🌐️World3dHost/🌤️view-environment/🟦️.ts")>(),
  worldWebglAvailable: () => true,
}));

vi.mock("@react-three/fiber", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  const three = await import("three");
  const localFixture = (await import("../../🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🖱️pointer-gestures.json")).default;
  const pose = localFixture.scene.camera;
  const camera = new three.PerspectiveCamera(pose.fov, localFixture.viewport.width / localFixture.viewport.height, 0.1, 1000);
  camera.up.set(0, 0, 1);
  camera.position.set(pose.position[0]!, pose.position[1]!, pose.position[2]!);
  camera.lookAt(pose.target[0]!, pose.target[1]!, pose.target[2]!);
  camera.updateMatrixWorld(true);
  camera.updateProjectionMatrix();
  const initialCamera = camera.clone();
  const canvas = document.createElement("canvas");
  Object.defineProperties(canvas, {
    clientWidth: { value: localFixture.viewport.width },
    clientHeight: { value: localFixture.viewport.height },
  });
  const state = { camera, events: { connected: canvas }, gl: { domElement: canvas }, scene: new three.Scene(), size: { width: localFixture.viewport.width, height: localFixture.viewport.height }, raycaster: new three.Raycaster(), invalidate: () => {}, get: () => pictureView ?? { camera, controls: null } };
  return { ...actual, useFrame: () => {}, useThree: (selector?: (value: typeof state) => unknown) => { seams.resetCamera = () => camera.copy(initialCamera); return selector ? selector(state) : state; }, useLoader: () => null };
});

vi.mock("@semio-tech/framework/infinite/world/r3f", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return {
    ...actual,
    WorldCanvas: ({ children, overlay, onPointerMissed }: { children?: ReactNode; overlay?: ReactNode; onPointerMissed?: (event: MouseEvent) => void }) => {
      canvasRenders += 1;
      seams.onPointerMissed = onPointerMissed ?? null;
      return createElement("div", { "data-testid": "world-canvas" }, overlay, children);
    },
    WorldOrbitGated: ({ onCamera }: { onCamera?: (camera: CameraPose) => void }) => {
      seams.onCamera = onCamera ?? null;
      return null;
    },
    WorldOrbitViewControls: ({ projectionSpec, externalPendingSpec, onExternalPendingSpecClear, onCameraChange }: { projectionSpec: WorldProjectionSpec; externalPendingSpec?: WorldProjectionSpec | null; onExternalPendingSpecClear?: () => void; onCameraChange?: typeof seams.onGizmo }) => {
      seams.projectionSpec = projectionSpec;
      seams.externalPendingProjection = externalPendingSpec ?? null;
      seams.onPendingProjectionClear = onExternalPendingSpecClear ?? null;
      seams.onGizmo = onCameraChange ?? null;
      return null;
    },
    WorldProjectionRig: ({ spec, state }: { spec: WorldProjectionSpec; state: NonNullable<typeof seams.rigState> }) => {
      seams.projectionSpec = spec;
      seams.rigState = state;
      return null;
    },
    WorldOrbitViewSnapGateProvider: ({ children }: { children?: ReactNode }) => createElement("div", null, children),
    WorldLodBridge: ({ children }: { children?: ReactNode }) => createElement("div", null, children),
    WorldVolumeLayer: () => null,
    WorldReferenceLayer: () => null,
  };
});

import picturePublication from "../../🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🖼️picture-publication.json";
import { WorldPictureRequest } from "../../🧱️elements/🌐️World3dHost/🖼️picture/🟦️.tsx";
import type { WorldPictureStatus, WorldPictureView } from "../../🧱️elements/🌐️World3dHost/🖼️picture/🟦️.ts";
import { World3dHost } from "../../🧱️elements/🌐️World3dHost/🟦️.tsx";
import { getWorldCatalogueDropPreview } from "../../🧱️elements/🌐️World3dHost/🗂️catalogue-drop/🟦️.tsx";
import { componentPickMergeMode } from "../../🧱️elements/🌐️World3dHost/🎯️marquee-and-bridges/🟦️.tsx";
import hoverOwnership from "./hover-ownership.json";
import { leftoverBrushRetainGuestHoverV1 } from "../../🧱️elements/🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { clearPendingWorldProjection, clearPendingWorldProjections, registerPendingWorldProjection, World3dWindowViewRegistryV1, World3dWindowViewStoreContext, World3dWindowViewStoreV1 } from "../../🧱️elements/🌐️World3dHost/🪟️window-view-store/🟦️.tsx";
import { world3dSelectionActionArgs } from "../../🧱️elements/🌐️World3dHost/🖱️interaction-domain-args/🟦️.ts";
import { WindowInstanceIdContext } from "../../🧱️elements/🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { SetWindowIconContext, SetWindowTitleContext } from "../../🧱️elements/🏛️ShellHost/🎚️shell-model/🟦️.tsx";
import { LocalDocumentOwnerContext, LocalDocumentOwnerRegistryV1 } from "../../🧱️elements/🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { collectLocalPresenceWindowViewsV1, publishArtifactPresenceRosterV1, clearArtifactPresenceRosterV1, publishLocalPresenceActorV1 } from "../../🧱️elements/👕️canvas-presence/🟦️.ts";
const presenceOwners = new LocalDocumentOwnerRegistryV1();

it("publishes only the live mounted picture request", async () => {
  const { initial, retired, current, bytes } = picturePublication;
  const completion: Array<(blob: Blob | null) => void> = [];
  pictureView = {
    gl: {
      domElement: { toBlob: (done) => { completion.push(done); } },
      capabilities: { maxTextureSize: 4096 },
      getPixelRatio: () => 1,
      setPixelRatio: () => {},
      getSize: () => new Vector2(32, 24),
      setSize: () => {},
      getClearAlpha: () => 0,
      setClearAlpha: () => {},
      render: () => {},
    },
    scene: new Scene(),
    camera: new PerspectiveCamera(),
    invalidate: () => {},
  };
  downloads.picture.mockClear();
  let frameId = 0;
  let status: WorldPictureStatus | null = null;
  const frames = new Map<number, FrameRequestCallback>();
  const requestFrame = vi.spyOn(window, "requestAnimationFrame").mockImplementation(callback => {
    frames.set(++frameId, callback);
    return frameId;
  });
  const cancelFrame = vi.spyOn(window, "cancelAnimationFrame").mockImplementation(id => { frames.delete(id); });
  const flushFrame = () => {
    const pending = [...frames.values()];
    frames.clear();
    act(() => { for (const callback of pending) callback(0); });
  };
  const onStatus = (next: WorldPictureStatus | null) => { status = next; };
  const element = (id: string) => <WorldPictureRequest request={{ id, filename: id, transparent: true }} onStatus={onStatus} />;
  const canvas = render(element(initial));
  try {
    expect(completion).toHaveLength(0);
    canvas.rerender(element(retired));
    expect(status).toMatchObject({ error: false });
    expect(completion).toHaveLength(0);
    flushFrame();
    expect(completion).toHaveLength(0);
    flushFrame();
    expect(completion).toHaveLength(1);
    canvas.rerender(element(current));
    flushFrame();
    flushFrame();
    expect(completion).toHaveLength(2);
    await act(async () => {
      const png = new NodeBlob([new Uint8Array(bytes)], { type: "image/png" });
      completion[0]!(png);
      completion[1]!(png);
    });
    expect(downloads.picture).toHaveBeenCalledExactlyOnceWith(`${current}.png`, "image/png", new Uint8Array(bytes));
    canvas.rerender(element(current));
    expect(frames.size).toBe(0);
    canvas.rerender(element("cancel-before-frame"));
    act(() => status?.cancel());
    flushFrame();
    expect(completion).toHaveLength(2);
    expect(status).toBeNull();
  } finally {
    canvas.unmount();
    requestFrame.mockRestore();
    cancelFrame.mockRestore();
    pictureView = null;
  }
});

describe("leftover brush guest hover retain", () => {
  for (const row of hoverOwnership) {
    it(row.name, () => {
      const leftover = { ids: [], hoveredId: row.hover, hoveredDomain: "vortex", gumballActive: false, gumballAnchorId: null, activeUtility: row.overlay };
      expect(leftoverBrushRetainGuestHoverV1(row.utility, leftover)).toBe(row.expected ?? undefined);
    });
  }
});

const gesture = (id: string): Gesture => {
  const found = fixture.gestures.find((entry) => entry.id === id);
  if (!found) throw new Error(`fixture gesture ${id} missing`);
  return found;
};

function mountHost(pane?: { readonly scope?: ReturnType<typeof createShellScope>; readonly runtimeKey?: string; readonly surfaceId: string; readonly windowInstanceId: string; readonly onTitle?: (windowId: string, title: string) => void; readonly onIcon?: (windowId: string, iconId: string) => void; readonly viewStore?: World3dWindowViewStoreV1 }, scene: Omit<typeof fixture.scene, "instances"> & { readonly instances: readonly Record<string, unknown>[]; readonly vorticesJson?: string } = fixture.scene, onAction?: (action: Dispatched) => Promise<void>): { readonly dispatched: readonly Dispatched[]; readonly host: HTMLElement; readonly meshes: readonly HTMLElement[]; readonly unmount: () => void } {
  const dispatched: Dispatched[] = [];
  const runtimeKey = pane?.runtimeKey ?? "world-fixture";
  const owner = presenceOwners.acquire({ pluginId: "fem", appId: "fem3d", sessionInstanceId: 1, runtimeKey, clientInstanceId: runtimeKey });
  const content = createElement(LocalDocumentOwnerContext.Provider, { value: owner }, createElement(SetWindowTitleContext.Provider, { value: pane?.onTitle ?? null }, createElement(SetWindowIconContext.Provider, { value: pane?.onIcon ?? null }, createElement(World3dWindowViewStoreContext.Provider, { value: pane?.viewStore ?? null },
    createElement(
      WindowInstanceIdContext.Provider,
      { value: pane?.windowInstanceId ?? scene.windowInstanceId },
      createElement(World3dHost as never, {
        node: {
          type: "componentScene",
          surfaceId: pane?.surfaceId ?? scene.surfaceId,
          controllerId: scene.controllerId,
          componentKind: "world-3d",
          world3d: {
            cameraJson: JSON.stringify(scene.camera),
            meshesJson: JSON.stringify(scene.meshes),
            instancesJson: JSON.stringify(scene.instances),
            selectionJson: scene.selectionJson,
            vorticesJson: scene.vorticesJson ?? "[]",
            attractionsJson: "[]",
            interactionJson: scene.interactionJson,
            domainId: scene.domainId,
            domainGranularityId: scene.domainGranularityId,
          },
        },
        onAction: (action: Dispatched) => {
          dispatched.push(action);
          return onAction?.(action) ?? Promise.resolve();
        },
      }),
    ),
  ))));
  const view = render(pane?.scope ? createElement(ShellScopeProvider, { scope: pane.scope, children: content }) : content);
  const host = view.container.querySelector(".semio-world-3d-host") as HTMLElement;
  const { left, top, width, height } = fixture.viewport;
  host.getBoundingClientRect = () => ({ x: left, y: top, left, top, width, height, right: left + width, bottom: top + height, toJSON: () => ({}) }) as DOMRect;
  return { dispatched, host, meshes: [...host.querySelectorAll('mesh:not([name="world3d-shadow-catcher"])')] as HTMLElement[], unmount: view.unmount };
}

const only = (dispatched: readonly Dispatched[], action: string): readonly Dispatched[] => dispatched.filter((entry) => entry.action === action);

function expectSelection(entry: Dispatched | undefined, expected: Gesture["expect"]): void {
  expect(entry, `no ${expected.action} dispatched`).toBeTruthy();
  expect(entry!.controllerId).toBe(fixture.scene.controllerId);
  expect(entry!.args.surfaceId).toBe(fixture.scene.surfaceId);
  expect(entry!.args.windowId).toBe(fixture.scene.windowInstanceId);
  expect(entry!.args.domainId).toBe(expected.domainId);
  expect(entry!.args.merge).toBe(expected.merge);
  expect(mergeModes.vocabulary, `merge "${String(entry!.args.merge)}" is outside the ONE schema vocabulary`).toContain(entry!.args.merge);
  expect(entry!.args.method).toBe(expected.method);
  const targets = JSON.parse(String(entry!.args.targets)) as readonly { readonly granularity: string; readonly id: string }[];
  expect(targets).toEqual(expected.targets);
  expect(new Set(targets.map((target) => `${target.granularity}\u0000${target.id}`)).size, `[TRACE] duplicate topology target pair in ${JSON.stringify(targets)}`).toBe(targets.length);
}

export function testWorld3dInteraction(): void {
  describe("🖱️ world 3d host gestures on a domain-bound scene", () => {
    beforeEach(() => {
      seams.resetCamera?.();
      const createElement = document.createElement.bind(document);
      vi.spyOn(document, "createElement").mockImplementation((name, options) => {
        const element = createElement(name, options);
        if (name === "group") {
          const ref = new Group();
          Object.assign(element, {
            userData: ref.userData, matrix: ref.matrix, position: ref.position, quaternion: ref.quaternion,
            scale: ref.scale, updateMatrixWorld: ref.updateMatrixWorld.bind(ref),
          });
        } else if (name === "mesh") {
          const ref = new Mesh();
          Object.assign(element, { geometry: ref.geometry, updateMorphTargets: ref.updateMorphTargets.bind(ref) });
        }
        return element;
      });
    });

    it("allocates no canvas texture for a terrainless preview", () => {
      const getContext = vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
      const view = mountHost();
      expect(view.meshes).toHaveLength(fixture.scene.instances.length);
      expect(getContext).not.toHaveBeenCalled();
    });
    it("publishes the mounted orbit camera through the canonical document view and clears it on owner retirement", async () => {
      vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(fixture.viewport.width);
      vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(fixture.viewport.height);
      const runtimeKey = "mounted-fem3d-presence";
      publishLocalPresenceActorV1(runtimeKey, "self-orbit");
      publishArtifactPresenceRosterV1(runtimeKey, [{ actor: "peer-orbit", connectedAtMs: 1, color: 3, views: [{ windowId: fixture.scene.windowInstanceId, space: "world", kind: { kind: "orbit", position: vector3(fixture.scene.camera.position), target: vector3(fixture.scene.camera.target), up: [0, 0, 1], fov: fixture.scene.camera.fov }, size: [fixture.viewport.width, fixture.viewport.height], pointer: vector3(fixture.scene.camera.target) }] }] as never);
      const view = mountHost({ surfaceId: fixture.scene.surfaceId, windowInstanceId: fixture.scene.windowInstanceId, runtimeKey });
      await act(async () => { await new Promise(resolve => setTimeout(resolve, 80)); });
      const initial = collectLocalPresenceWindowViewsV1(runtimeKey)[0];
      expect(initial?.windowId).toBe(fixture.scene.windowInstanceId);
      expect(initial?.kind).toMatchObject({ kind: "orbit", position: fixture.scene.camera.position, target: fixture.scene.camera.target });
      expect(initial?.pointer).toBeUndefined();
      expect(view.host.querySelector('[data-peer-actor="peer-orbit"]')).not.toBeNull();
      const camera = gesture("orbit-completes-into-one-setcamera").steps!.at(-1)!;
      act(() => seams.onCamera!({ position: vector3(camera.position), target: vector3(camera.target), zoom: camera.zoom }));
      await act(async () => { await new Promise(resolve => setTimeout(resolve, 80)); });
      const updated = collectLocalPresenceWindowViewsV1(runtimeKey)[0];
      expect(updated?.kind).toMatchObject({ kind: "orbit", position: camera.position, target: camera.target });
      act(() => presenceOwners.retireAll());
      expect(collectLocalPresenceWindowViewsV1(runtimeKey)).toEqual([]);
      expect(view.host.querySelector('[data-peer-actor="peer-orbit"]')).toBeNull();
      view.unmount();
      clearArtifactPresenceRosterV1(runtimeKey);
      publishLocalPresenceActorV1(runtimeKey, null);
    });
    afterEach(() => { cleanup(); presenceOwners.retireAll(); vi.restoreAllMocks(); });

    it("renders exactly one pickable mesh per scene instance", () => {
      const { meshes } = mountHost();
      expect(meshes.length).toBe(fixture.scene.instances.length);
    });

    it("shares a ghost between sibling panes without leaking to another shell with the same IDs", async () => {
      const { CATALOGUE_DRAG_MIME, catalogueTreeDragController } = await import("@semio-tech/ui-react");
      const editor = () => createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
      const left = editor();
      const right = editor();
      const pane = (scope: typeof left, id: string) => mountHost({ scope, surfaceId: id, windowInstanceId: id }).host;
      const hosts = [pane(left, "main"), pane(left, "detail"), pane(right, "main")];
      const source = catalogueTreeDragController().pointerPaletteDrag!;
      const point = fixturePointerProjection()(cataloguePlacement.position);
      source.begin(JSON.stringify(cataloguePlacement.payload), [CATALOGUE_DRAG_MIME], point.pointerId, left.rootRef);
      try {
        fireEvent.pointerMove(window, point);
        expect(hosts.map(host => host.hasAttribute("data-puzzle3d-fixture-drag-active"))).toEqual(cataloguePlacement.previewPanes);
      } finally {
        act(() => source.cancel());
      }
    });

    it.each(pointerOwners.catalogueDrops)("routes $name to the exposed pane only", async ({ owner }) => {
      const { CATALOGUE_DRAG_MIME, catalogueTreeDragController } = await import("@semio-tech/ui-react");
      const panes = pointerOwners.surfaces.map(({ surfaceId, windowId }) => mountHost({ surfaceId, windowInstanceId: windowId }));
      const previous = Object.getOwnPropertyDescriptor(document, "elementFromPoint");
      const top = owner ? panes[1]!.host : document.body;
      Object.defineProperty(document, "elementFromPoint", { configurable: true, value: () => top });
      const source = catalogueTreeDragController().pointerPaletteDrag!;
      const pointer = fixturePointerProjection()(cataloguePlacement.position);
      source.begin(JSON.stringify(pointerOwners.cataloguePayload), [CATALOGUE_DRAG_MIME], pointer.pointerId);
      try {
        fireEvent.pointerMove(window, pointer);
        fireEvent.pointerUp(window, pointer);
        const actions = panes.flatMap(pane => only(pane.dispatched, "addObjectKind"));
        expect(actions.map(action => action.args)).toEqual(owner ? [expect.objectContaining({ windowId: owner, surfaceId: owner })] : []);
      } finally {
        source.cancel();
        if (previous) Object.defineProperty(document, "elementFromPoint", previous);
        else Reflect.deleteProperty(document, "elementFromPoint");
      }
    });

    it("ignores catalogue drags in a read-only world", async () => {
      const { CATALOGUE_DRAG_MIME, catalogueTreeDragController } = await import("@semio-tech/ui-react");
      const { dispatched } = mountHost(undefined, { ...fixture.scene, selectionJson: JSON.stringify({ ...JSON.parse(fixture.scene.selectionJson), interactive: false }) });
      const source = catalogueTreeDragController().pointerPaletteDrag!;
      const pointer = fixturePointerProjection()(cataloguePlacement.position);
      source.begin(JSON.stringify(cataloguePlacement.payload), [CATALOGUE_DRAG_MIME], pointer.pointerId);
      try {
        fireEvent.pointerMove(window, pointer);
        expect(getWorldCatalogueDropPreview(fixture.scene.controllerId)).toBeNull();
        fireEvent.pointerUp(window, pointer);
        expect(only(dispatched, "addObjectKind")).toHaveLength(0);
      } finally {
        source.cancel();
      }
    });

    it.each(cataloguePlacement.finishes)("clears catalogue placement on $finish without a stray placement", async ({ finish, placements }) => {
      const { CATALOGUE_DRAG_MIME, catalogueTreeDragController } = await import("@semio-tech/ui-react");
      const { host, dispatched } = mountHost();
      const source = catalogueTreeDragController().pointerPaletteDrag!;
      const pointer = fixturePointerProjection()(cataloguePlacement.position);
      const preview = () => getWorldCatalogueDropPreview(fixture.scene.controllerId);
      source.begin(JSON.stringify(cataloguePlacement.payload), [CATALOGUE_DRAG_MIME], pointer.pointerId);
      try {
        fireEvent.pointerMove(window, pointer);
        expect(preview()?.origin).toEqual(cataloguePlacement.position.map((value) => expect.closeTo(value)));
        expect(host.hasAttribute("data-puzzle3d-fixture-drag-active")).toBe(true);
        if (finish !== "release") act(() => source.cancel());
        if (finish === "cancel") {
          fireEvent.pointerCancel(window, pointer);
          expect(preview()).toBeNull();
        }
        fireEvent.pointerUp(window, pointer);
        source.cancel();
        fireEvent.pointerUp(window, pointer);
        expect(preview()).toBeNull();
        expect(host.hasAttribute("data-puzzle3d-fixture-drag-active")).toBe(false);
        const actions = only(dispatched, "addObjectKind");
        expect(actions).toHaveLength(placements);
        if (placements) expect(actions[0]!.args).toMatchObject({
          ...cataloguePlacement.payload,
          placementId: expect.stringMatching(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/),
          windowId: fixture.scene.windowInstanceId,
          surfaceId: fixture.scene.surfaceId,
          origin: cataloguePlacement.position.map((value) => expect.closeTo(value)),
        });
      } finally {
        source.cancel();
      }
    });

    it("keeps native catalogue placement separate from pointer release and clears a departing ghost", async () => {
      const { CATALOGUE_DRAG_MIME, catalogueTreeDragController } = await import("@semio-tech/ui-react");
      const { host, dispatched } = mountHost();
      const controller = catalogueTreeDragController();
      const item = { id: cataloguePlacement.payload.objectKind, label: cataloguePlacement.payload.objectKind, dragData: { [CATALOGUE_DRAG_MIME]: JSON.stringify(cataloguePlacement.payload) } };
      const source = { sourceItem: item, items: [item], section: { id: "catalogue", items: [item] } };
      const pointer = fixturePointerProjection()(cataloguePlacement.position);
      controller.onDragStart?.(source);
      try {
        const enter = new MouseEvent("dragenter", { ...pointer, bubbles: true, cancelable: true });
        Object.defineProperty(enter, "dataTransfer", { value: { types: [CATALOGUE_DRAG_MIME] } });
        act(() => { host.dispatchEvent(enter); });
        expect(host.hasAttribute("data-puzzle3d-fixture-drag-active")).toBe(true);
        fireEvent.pointerUp(window, pointer);
        expect(only(dispatched, "addObjectKind")).toHaveLength(0);
        act(() => {
          host.dispatchEvent(new MouseEvent("dragleave", { clientX: fixture.viewport.left - 1, clientY: pointer.clientY, bubbles: true }));
        });
        expect(host.hasAttribute("data-puzzle3d-fixture-drag-active")).toBe(false);
      } finally {
        controller.onDragEnd?.(source);
      }
    });

    it("coalesces the unbound vortex hover to the latest marker until the guest settles", async () => {
      const settleFirst = Promise.withResolvers<void>();
      const { markers, held, settled } = fixture.vortexHover;
      const { dispatched, meshes } = mountHost(undefined, {
        ...fixture.scene,
        domainId: "",
        instances: [],
        vorticesJson: JSON.stringify(markers),
      }, (action) => action.action === "worldVortexHover" && action.args.fullId === held[0] ? settleFirst.promise : Promise.resolve());
      const proxies = meshes.filter((mesh) => mesh.querySelector("meshBasicMaterial"));
      expect(proxies).toHaveLength(markers.length);
      const sent = () => only(dispatched, "worldVortexHover").map((action) => action.args.fullId);
      act(() => {
        for (const proxy of proxies) proxy.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
      });
      expect(sent()).toEqual(held);
      await act(async () => { settleFirst.resolve(); });
      expect(sent()).toEqual(settled);
    });

    it.each(relocate.finishes)("keeps a relative relocate preview through pointermove and $finish", async ({ finish, commits }) => {
      const [instance] = fixture.scene.instances;
      const settled = Promise.withResolvers<void>();
      const { host, dispatched, unmount } = mountHost(undefined, {
        ...fixture.scene,
        instances: [{ ...instance, position: relocate.origin, rotation: relocate.rotation, scale: relocate.scale }],
        interactionJson: JSON.stringify({ activeUtility: "worldRelocate" }),
      }, (action) => action.action === "worldRelocate" ? settled.promise : Promise.resolve());
      const pointer = fixturePointerProjection();
      const preview = () => getWorldCatalogueDropPreview(fixture.scene.controllerId);
      fireEvent.pointerDown(host, pointer(relocate.grab));
      expect(preview()?.origin).toEqual(relocate.origin);
      expect(host.hasAttribute("data-puzzle3d-fixture-drag-active")).toBe(true);
      const rendersAtStart = canvasRenders;
      for (let step = 1; step <= relocate.moves; step += 1) {
        const point = relocate.grab.map((start, axis) => start + (relocate.target[axis]! - start) * step / relocate.moves);
        fireEvent.pointerMove(host, pointer(point));
      }
      const live = preview();
      expect(live?.origin).toEqual(relocate.expected.map((value) => expect.closeTo(value)));
      expect(live).toMatchObject({ rotation: relocate.rotation, scale: relocate.scale });
      expect(canvasRenders).toBe(rendersAtStart);
      expect(only(dispatched, "worldRelocate")).toHaveLength(0);
      if (finish === "release") {
        fireEvent.pointerUp(host, pointer(relocate.target));
        expect(preview()?.origin).toEqual(live?.origin);
      }
      await act(async () => {
        settled.resolve();
        if (finish === "cancel") fireEvent.pointerCancel(host, pointer(relocate.target));
        if (finish === "escape") {
          fireEvent.keyDown(window, { key: "Escape" });
          fireEvent.pointerUp(host, pointer(relocate.target));
        }
        if (finish === "pinch") {
          const second = { ...pointer(relocate.target), pointerId: 2, pointerType: "touch" };
          fireEvent.pointerDown(host, second);
          fireEvent.pointerUp(host, second);
          fireEvent.pointerUp(host, pointer(relocate.target));
        }
        if (finish === "blur") fireEvent.blur(window);
        if (finish === "unmount") unmount();
      });
      expect(preview()).toBeNull();
      expect(host.hasAttribute("data-puzzle3d-fixture-drag-active")).toBe(false);
      const actions = only(dispatched, "worldRelocate");
      expect(actions).toHaveLength(commits);
      if (commits) expect(actions[0]!.args).toMatchObject({ objectId: instance!.id, position: live?.origin });
    });

    it.each(instanceTitles.instances)("preserves the authored $title title while applying its initial projection", (pane) => {
      const onTitle = vi.fn();
      const onIcon = vi.fn();
      registerPendingWorldProjection(pane.id, pane.initialProjection as WorldProjectionSpec);
      try {
        mountHost({ surfaceId: fixture.scene.surfaceId, windowInstanceId: pane.id, onTitle, onIcon });
        expect(onTitle.mock.calls).toEqual([]);
        expect(onIcon.mock.calls).toEqual([[pane.id, pane.projectionIcon]]);
        expect(seams.onGizmo).not.toBeNull();
        act(() => seams.onGizmo?.(gizmoPose(fixture.scene.camera, pane.initialProjection as WorldProjectionSpec)));
        expect(onTitle.mock.calls).toEqual([[pane.id, pane.projectionTitle]]);
      } finally {
        clearPendingWorldProjection(pane.id);
      }
    });

    it("retains the selected projection and camera across a live window remount, then retires them with the window", () => {
      const retained = instanceTitles.retainedViewport;
      const store = new World3dWindowViewStoreV1();
      store.admitOwner(retained.owner);
      registerPendingWorldProjection(retained.windowId, retained.initialProjection as WorldProjectionSpec);
      try {
        const first = mountHost({ surfaceId: fixture.scene.surfaceId, windowInstanceId: retained.windowId, viewStore: store });
        expect(seams.projectionSpec).toEqual(retained.initialProjection);
        act(() => seams.onGizmo?.(gizmoPose(retained.selectedCamera, retained.selectedCamera.projectionSpec as WorldProjectionSpec)));
        expect(seams.projectionSpec).toEqual(retained.selectedCamera.projectionSpec);
        expect(seams.rigState).toMatchObject(retained.selectedCamera);
        first.unmount();

        const remounted = mountHost({ surfaceId: fixture.scene.surfaceId, windowInstanceId: retained.windowId, viewStore: store });
        expect(seams.projectionSpec).toEqual(retained.selectedCamera.projectionSpec);
        expect(seams.rigState).toMatchObject(retained.selectedCamera);
        remounted.unmount();

        store.retire(retained.windowId);
        mountHost({ surfaceId: fixture.scene.surfaceId, windowInstanceId: retained.windowId, viewStore: store });
        expect(seams.projectionSpec).toEqual(retained.initialProjection);
      } finally {
        clearPendingWorldProjection(retained.windowId);
      }
    });

    it("retains a projection transition through snap start until its final camera is accepted", () => {
      const retained = instanceTitles.retainedViewport;
      const store = new World3dWindowViewStoreV1();
      store.admitOwner(retained.owner);
      registerPendingWorldProjection(retained.windowId, retained.initialProjection as WorldProjectionSpec);
      try {
        const seeded = mountHost({ surfaceId: fixture.scene.surfaceId, windowInstanceId: retained.windowId, viewStore: store });
        seeded.unmount();
        store.write(retained.windowId, { ...store.read(retained.windowId)!, pendingProjectionSpec: retained.selectedCamera.projectionSpec as WorldProjectionSpec });

        const started = mountHost({ surfaceId: fixture.scene.surfaceId, windowInstanceId: retained.windowId, viewStore: store });
        expect(seams.externalPendingProjection).toEqual(retained.selectedCamera.projectionSpec);
        act(() => seams.onPendingProjectionClear?.());
        started.unmount();

        const remounted = mountHost({ surfaceId: fixture.scene.surfaceId, windowInstanceId: retained.windowId, viewStore: store });
        expect(seams.externalPendingProjection).toEqual(retained.selectedCamera.projectionSpec);
        act(() => seams.onGizmo?.(gizmoPose(retained.selectedCamera, retained.selectedCamera.projectionSpec as WorldProjectionSpec)));
        expect(store.read(retained.windowId)?.pendingProjectionSpec).toBeNull();
        remounted.unmount();

        mountHost({ surfaceId: fixture.scene.surfaceId, windowInstanceId: retained.windowId, viewStore: store });
        expect(seams.externalPendingProjection).toBeNull();
        expect(seams.rigState).toMatchObject(retained.selectedCamera);
      } finally {
        clearPendingWorldProjection(retained.windowId);
      }
    });

    it("keeps a spawned viewport when the primary owner retires and drops the retired owner's boot seed", () => {
      const retained = instanceTitles.retainedViewport;
      const registry = new World3dWindowViewRegistryV1();
      const primaryOwner = `${retained.owner}:primary`;
      const spawnedOwner = `${retained.owner}:spawned`;
      const spawned = registry.scope(spawnedOwner);
      const first = mountHost({ surfaceId: fixture.scene.surfaceId, windowInstanceId: retained.windowId, viewStore: spawned });
      act(() => seams.onGizmo?.(gizmoPose(retained.selectedCamera, retained.selectedCamera.projectionSpec as WorldProjectionSpec)));
      first.unmount();

      registry.scope(primaryOwner);
      registry.retireOwner(primaryOwner);
      const surviving = mountHost({ surfaceId: fixture.scene.surfaceId, windowInstanceId: retained.windowId, viewStore: registry.scope(spawnedOwner) });
      expect(seams.rigState).toMatchObject(retained.selectedCamera);
      surviving.unmount();

      registerPendingWorldProjection(retained.windowId, retained.initialProjection as WorldProjectionSpec);
      clearPendingWorldProjections([retained.windowId]);
      mountHost({ surfaceId: fixture.scene.surfaceId, windowInstanceId: retained.windowId, viewStore: registry.scope(`${retained.owner}:replacement`) });
      expect(seams.projectionSpec).toEqual(worldProjectionDefaults("threePoint"));
    });

    it("names its own window instance on every pane of one document surface", () => {
      for (const pane of identity.panes) {
        const { host } = mountHost({ surfaceId: pane.documentSurface, windowInstanceId: pane.window });
        expect(host.getAttribute("data-surface-id")).toBe(pane.identity.surfaceId);
        expect(host.getAttribute("data-window-instance-id")).toBe(pane.window);
        cleanup();
      }
    });

    for (const id of ["instance-pick-replaces", "instance-pick-additive", "instance-pick-subtractive", "instance-pick-subtractive-on-command", "instance-pick-invertive", "second-instance-of-one-topology-id-pick"] as const) {
      it(`dispatches interactionSelect for the topology target on ${id}`, () => {
        const spec = gesture(id);
        const { dispatched, meshes } = mountHost();
        const index = fixture.scene.instances.findIndex((instance) => instance.id === spec.instanceId);
        fireEvent.click(meshes[index]!, spec.modifiers);
        const selects = only(dispatched, "interactionSelect");
        expect(selects.length).toBe(1);
        expectSelection(selects[0], spec.expect);
      });
    }

    it("collapses repeated topology ids into one wire target in the selection args builder", () => {
      const spec = gesture("repeated-ids-collapse-in-the-args-builder");
      const ids = spec.ids!;
      expect(new Set(ids).size, "[TRACE] the fixture must hand the builder a repeated id or the law proves nothing").toBeLessThan(ids.length);
      const args = world3dSelectionActionArgs(fixture.scene.domainId, spec.granularity!, ids, spec.expect.merge! as MergeMode);
      expect(args.domainId).toBe(spec.expect.domainId);
      expect(args.merge).toBe(spec.expect.merge);
      expect(args.method).toBe(spec.expect.method);
      expect(JSON.parse(args.targets)).toEqual(spec.expect.targets);
    });

    it("resolves every declared modifier chord to its schema merge word and never to range", () => {
      for (const row of mergeModes.modifierPolicy.rows) {
        const { dispatched, meshes } = mountHost();
        fireEvent.click(meshes[0]!, row.modifiers);
        const selects = only(dispatched, "interactionSelect");
        expect(selects.length, `${row.id} dispatched ${selects.length} selects`).toBe(1);
        expect(selects[0]!.args.merge, `${row.id} must resolve to ${row.pick}`).toBe(row.pick);
        expect(componentPickMergeMode(row.pick as MergeMode), `[TRACE] ${row.id} component pick`).toBe(row.componentPick);
        for (const never of mergeModes.modifierPolicy.neverEmitted) expect(selects[0]!.args.merge).not.toBe(never);
        cleanup();
      }
    });

    for (const id of ["instance-hover", "instance-hover-override"] as const) {
      it(`dispatches interactionHover with the resolved target on ${id}`, () => {
        const spec = gesture(id);
        const { dispatched, meshes } = mountHost();
        const index = fixture.scene.instances.findIndex((instance) => instance.id === spec.instanceId);
        fireEvent.pointerMove(meshes[index]!);
        const hovers = only(dispatched, "interactionHover");
        expect(hovers.length).toBe(1);
        expect(hovers[0]!.args.domainId).toBe(spec.expect.domainId);
        expect(hovers[0]!.args.channel).toBe(spec.expect.channel);
        expect(JSON.parse(String(hovers[0]!.args.targets))).toEqual(spec.expect.targets);
        cleanup();
      });
    }

    it("clears the domain selection when a click hits no instance", () => {
      const spec = gesture("background-click-clears");
      const { dispatched } = mountHost();
      expect(seams.onPointerMissed).toBeTruthy();
      seams.onPointerMissed!(new MouseEvent("click", spec.modifiers));
      const selects = only(dispatched, "interactionSelect");
      expect(selects.length).toBe(1);
      expectSelection(selects[0], spec.expect);
    });

    for (const row of hoverTargets.cases) {
      it(`retains the ${row.name} target when the canvas misses its hovered instance`, () => {
        const scene = { ...fixture.scene, selectionJson: JSON.stringify({ ...JSON.parse(fixture.scene.selectionJson), hoveredId: row.expected.id }), domainId: row.domain, domainGranularityId: row.defaultGranularity, instances: [{ ...fixture.scene.instances[0]!, interactionId: undefined, ...row.instance }] };
        const { dispatched, meshes, host } = mountHost(undefined, scene);
        fireEvent.pointerMove(meshes[0]!);
        seams.onPointerMissed!(new MouseEvent("click"));
        expect(JSON.parse(String(only(dispatched, "interactionHover")[0]!.args.targets))).toEqual([row.expected]);
        const selected = only(dispatched, "interactionSelect")[0]!;
        expect(selected.args.domainId).toBe(row.domain);
        expect(JSON.parse(String(selected.args.targets))).toEqual([row.expected]);
        act(() => { host.dispatchEvent(new PointerEvent("pointerout", { bubbles: true, relatedTarget: document.body })); });
        seams.onPointerMissed!(new MouseEvent("click"));
        expect(JSON.parse(String(only(dispatched, "interactionSelect")[1]!.args.targets))).toEqual([]);
      });
    }

    it("debounces a completed orbit gesture into exactly one setCamera carrying the final pose", async () => {
      const spec = gesture("orbit-completes-into-one-setcamera");
      const { dispatched } = mountHost();
      expect(seams.onCamera).toBeTruthy();
      for (const step of spec.steps!) seams.onCamera!({ position: [step.position[0]!, step.position[1]!, step.position[2]!], target: [step.target[0]!, step.target[1]!, step.target[2]!], zoom: step.zoom });
      expect(only(dispatched, "setCamera").length).toBe(0);
      await new Promise((resolve) => setTimeout(resolve, fixture.cameraDebounceMs * 3));
      const cameras = only(dispatched, "setCamera");
      expect(cameras.length).toBe(spec.expect.dispatches);
      expect(cameras[0]!.args.windowId).toBe(fixture.scene.windowInstanceId);
      expect(cameras[0]!.args.camera).toEqual(spec.expect.camera);
    });

    it.each(orbitSelection)("keeps preview selection stable after $id", ({ pointerType, lane, moves, outside, selects }) => {
      const scene = {...fixture.scene, interactionJson: JSON.stringify({activeUtility: pointerType === "touch" ? "select" : null})};
      const {dispatched, host, meshes} = mountHost(undefined, scene);
      const press = {...fixturePointerProjection()(fixture.scene.instances[0]!.position), pointerType, isPrimary: true};
      const left = {...press, buttons: 1};
      fireEvent.pointerDown(host, left);
      for (const [index, [dx, dy]] of moves.entries()) {
        fireEvent.pointerMove(outside && index === 0 ? window : host, {
          ...left, clientX: press.clientX + dx!, clientY: press.clientY + dy!,
        });
      }
      const [releaseX, releaseY] = moves.at(-1) ?? [0, 0];
      const release = { ...press, clientX: press.clientX + releaseX!, clientY: press.clientY + releaseY! };
      fireEvent.pointerUp(host, {...release, buttons: 0});
      if (lane === "mesh") fireEvent.click(meshes[0]!, release);
      else act(() => seams.onPointerMissed?.(new MouseEvent("click", release)));
      expect(only(dispatched, "interactionSelect")).toHaveLength(selects);

      fireEvent.pointerDown(host, left);
      fireEvent.pointerUp(host, {...press, buttons: 0});
      fireEvent.click(meshes[0]!, press);
      expect(only(dispatched, "interactionSelect")).toHaveLength(selects + 1);
    });

    it.each(interruptions.touch)("routes a touch $id to exactly its chosen action", async ({held, picks, elapsedMs}) => {
      vi.useFakeTimers();
      try {
        const {dispatched, host, meshes} = mountHost();
        const point = {...fixturePointerProjection()(fixture.scene.instances[0]!.position), pointerType: "touch", isPrimary: true};
        fireEvent.pointerDown(host, {...point, buttons: 1});
        await act(async () => { await vi.advanceTimersByTimeAsync(elapsedMs); });
        expect(interruptions.heldAnnouncements.some(label => host.textContent?.includes(label))).toBe(held);
        fireEvent.pointerUp(host, {...point, buttons: 0});
        fireEvent.click(meshes[0]!, point);
        expect(only(dispatched, "interactionSelect")).toHaveLength(picks);
      } finally {
        vi.useRealTimers();
      }
    });

    it.each(interruptions.finishes)("commits the face only on release: $id", ({id, faceEdits}) => {
      const {dispatched, host} = mountHost();
      const start = {...fixturePointerProjection()(interruptions.face.point), pointerType: "touch", isPrimary: true};
      const edge = {...start, clientX: start.clientX + interruptions.face.offset};
      fireEvent.pointerDown(host, {...start, buttons: 1});
      expect(faceGesture.start).toBeTypeOf("function");
      act(() => faceGesture.start?.({
        objectId: fixture.scene.instances[0]!.id,
        faceId: 0,
        point: vector3(interruptions.face.point),
        normal: vector3(interruptions.face.normal),
      }));
      if (id === "pinch") {
        const second = {...edge, pointerId: 2, isPrimary: false};
        fireEvent.pointerDown(host, {...second, buttons: 1});
        fireEvent.pointerUp(host, {...second, buttons: 0});
      }
      if (id === "lost capture" || id === "another pointer lost capture") {
        act(() => { host.dispatchEvent(new PointerEvent("lostpointercapture", {...edge, bubbles: true, pointerId: id === "lost capture" ? start.pointerId : 12})); });
      }
      if (id === "another pointer canceled") fireEvent.pointerCancel(host, {...edge, pointerId: 12, buttons: 0});
      expect(only(dispatched, "worldFaceDragEnd")).toHaveLength(0);
      if (id === "cancel") fireEvent.pointerCancel(host, {...edge, buttons: 0});
      else fireEvent.pointerUp(host, {...edge, buttons: 0});
      expect(only(dispatched, "worldFaceDragEnd")).toHaveLength(faceEdits);
      fireEvent.pointerDown(host, {...start, buttons: 1});
      fireEvent.pointerUp(host, {...edge, buttons: 0});
      expect(only(dispatched, "worldFaceDragEnd")).toHaveLength(faceEdits);
    });

    it.each(interruptions.capture)("settles selection only for $id", ({pointerId, lostId, handoff, picks}) => {
      const {dispatched, host, meshes} = mountHost();
      const press = {...fixturePointerProjection()(fixture.scene.instances[0]!.position), pointerId, pointerType: "touch", isPrimary: true};
      fireEvent.pointerDown(host, {...press, buttons: 1});
      if (handoff) Object.defineProperty(host, "hasPointerCapture", {configurable: true, value: () => true});
      act(() => {
        (handoff ? meshes[0]! : host).dispatchEvent(new PointerEvent("lostpointercapture", {
          ...press, bubbles: true, pointerId: lostId, buttons: 1,
        }));
      });
      if (handoff) Reflect.deleteProperty(host, "hasPointerCapture");
      fireEvent.pointerUp(host, {...press, buttons: 0});
      fireEvent.click(meshes[0]!, press);
      expect(only(dispatched, "interactionSelect")).toHaveLength(picks);
      fireEvent.pointerDown(host, {...press, buttons: 1});
      fireEvent.pointerUp(host, {...press, buttons: 0});
      fireEvent.click(meshes[0]!, press);
      expect(only(dispatched, "interactionSelect")).toHaveLength(picks + 1);
    });

    it.each(focusOwnership.controls)("lets the $id own focus, input and shortcuts", ({tag, role, decorated, picks}) => {
      const first = fixture.scene.instances[0]!;
      const scene = {...fixture.scene, selectionJson: JSON.stringify({ids: [first.id]})};
      const {dispatched, host} = mountHost(undefined, scene);
      const control = document.createElement(tag);
      if (role) control.setAttribute("role", role);
      if (decorated) control.append(document.createElement("canvas"));
      control.tabIndex = 0;
      host.append(control);
      control.focus();
      const press = {...fixturePointerProjection()(first.position), pointerType: "mouse", isPrimary: true};
      fireEvent.pointerDown(control, {...press, buttons: 1});
      expect(document.activeElement).toBe(control);
      fireEvent.pointerUp(control, {...press, buttons: 0});
      expect(only(dispatched, "interactionSelect")).toHaveLength(picks);
      expect(fireEvent.keyDown(control, {key: "ArrowRight"})).toBe(true);
      expect(fireEvent.keyDown(control, {key: "F10", shiftKey: true})).toBe(true);
      expect(only(dispatched, "translateSelection")).toHaveLength(0);

      fireEvent.pointerDown(host, {...press, buttons: 1});
      expect(document.activeElement).toBe(host);
      fireEvent.pointerUp(host, {...press, buttons: 0});
      expect(only(dispatched, "interactionSelect")).toHaveLength(picks + 1);
    });

    it("retires model hover once when the pointer reaches a viewport control", async () => {
      const {dispatched, host, meshes} = mountHost();
      const mesh = meshes[0]!;
      const first = document.createElement("button");
      const second = document.createElement("button");
      host.append(first, second);
      const hovers = () => only(dispatched, "interactionHover").map(event => JSON.parse(String(event.args.targets)));
      await act(async () => { fireEvent.pointerMove(mesh); });
      expect(hovers()).toHaveLength(1);
      expect(hovers()[0]).not.toEqual([]);
      const path = [mesh, first, second, mesh];
      for (const [index, {clears}] of focusOwnership.hoverTransitions.entries()) {
        const previous = hovers().length;
        await act(async () => { path[index + 1]!.dispatchEvent(new PointerEvent("pointerover", {bubbles: true, relatedTarget: path[index]})); });
        expect(hovers().slice(previous)).toEqual(clears === 1 ? [[]] : []);
      }
      await act(async () => { fireEvent.pointerMove(mesh); });
      expect(hovers().at(-1)).toEqual(hovers()[0]);
    });

    it.each(focusOwnership.doubleClickTargets)("routes double-click selection from a $target", async ({target, picks}) => {
      const scene = {...fixture.scene, domainGranularityId: "object", instances: fixture.scene.instances.map(instance => ({...instance, interactionGranularity: "object"}))};
      const {dispatched, host, meshes} = mountHost(undefined, scene);
      const button = document.createElement("button");
      host.append(button);
      await act(async () => { fireEvent.pointerMove(meshes[0]!); });
      const recipient = target === "control" ? button : host;
      act(() => { recipient.dispatchEvent(new MouseEvent("dblclick", {bubbles: true})); });
      const selected = only(dispatched, "interactionSelect");
      expect(selected).toHaveLength(picks);
      if (picks) expect(JSON.parse(String(selected[0]!.args.targets))).toEqual([{granularity: "member", id: fixture.scene.instances[0]!.interactionId}]);
    });

    it.each(focusOwnership.entries)("routes focus away from an $id only when the dock owner changes", ({surfaceOwner, entryOwner, focus, panel}) => {
      const {host} = mountHost();
      const local = host.parentElement!;
      local.setAttribute("data-slot", "window");
      local.id = focusOwnership.windowId;
      host.setAttribute("data-window-instance-id", focusOwnership.windowId);
      const sibling = document.createElement("section");
      sibling.setAttribute("data-slot", "window");
      sibling.id = focusOwnership.windowId;
      document.body.append(sibling);
      const entry = document.createElement("input");
      entry.setAttribute("data-text-edit", "");
      const owner = surfaceOwner === entryOwner ? local : sibling;
      const panelElement = panel ? document.createElement("section") : null;
      if (panelElement) {
        panelElement.setAttribute("data-slot", "panel");
        owner.append(panelElement);
      }
      (panelElement ?? owner).append(entry);
      try {
        entry.focus();
        const point = {...fixturePointerProjection()(fixture.scene.instances[0]!.position), pointerType: "mouse", isPrimary: true};
        fireEvent.pointerDown(host, {...point, buttons: 1});
        expect(document.activeElement).toBe(focus === "entry" ? entry : host);
        fireEvent.pointerUp(host, {...point, buttons: 0});
      } finally {
        entry.remove();
        panelElement?.remove();
        sibling.remove();
      }
    });

    it("keeps secondary context gestures out of primary marquee selection", () => {
      const spec = fixture.secondaryContextGesture;
      const { dispatched, host } = mountHost();
      fireEvent.pointerDown(host, { button: spec.button, pointerId: 1, clientX: 40, clientY: 40 });
      fireEvent.pointerUp(host, { button: spec.button, pointerId: 1, clientX: 40, clientY: 40 });
      act(() => seams.onPointerMissed?.(new MouseEvent("click", { button: spec.button })));
      expect(only(dispatched, "interactionSelect").length).toBe(spec.selectionDispatches);
    });

    it("replaces the selection with the deduplicated topology targets on a marquee release", () => {
      const spec = gesture("marquee-release-replaces");
      const { dispatched, host } = mountHost();
      const path = spec.path!;
      fireEvent.pointerDown(host, { button: 0, pointerId: 1, clientX: path[0]!.x, clientY: path[0]!.y });
      for (const point of path.slice(1)) fireEvent.pointerMove(host, { pointerId: 1, clientX: point.x, clientY: point.y });
      fireEvent.pointerUp(host, { button: 0, pointerId: 1, clientX: path[path.length - 1]!.x, clientY: path[path.length - 1]!.y });
      const selects = only(dispatched, "interactionSelect");
      expect(selects.length).toBe(1);
      expectSelection(selects[0], spec.expect);
    });
  });
}

testWorld3dInteraction();
