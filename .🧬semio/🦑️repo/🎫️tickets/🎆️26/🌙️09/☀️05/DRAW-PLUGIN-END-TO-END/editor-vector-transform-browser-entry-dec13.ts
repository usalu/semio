import { Canvas2dHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx";
/** 🖼️ Exercise the real retained SurfaceView with controlled resource page arrivals. */
import { createElement, createRoot } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚛️react-port/🟦️.ts";
import { UiDocumentStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx";
import { GuestDocumentWindowContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { TreeWindowContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts";
import { SurfaceView } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖼️surface-views/🟦️.tsx";
import { registerComponentSceneHostV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🗺️element-host-registry/🟦️.ts";
import { WINDOW_RESOURCE, windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
/** 🖼️ Observe vector transform frames through the retained browser surface. */
import { scenePacket } from "./editor-composed-canvas-entry-dec13.ts";

type Point = readonly [number, number];
type Layer = {
  id: string;
  rect: readonly [number, number, number, number];
  rgba: readonly [number, number, number, number];
  groups: string[];
};
type Fixture = {
  viewport: Point;
  layers: Layer[];
  drag: { target: string; press: Point; intermediate: Point; release: Point };
  samples: { point: Point }[];
};
type SceneState = {
  layersJson?: string;
  rasterSourcesJson?: string;
  canvasFrame?: { baseHash?: string; overlayText?: string };
};
type Pointer = { action: string; args: { worldX: number; worldY: number; cancelled?: boolean } };

function layerRecord(layer: Layer) {
  const [x, y, width, height] = layer.rect;
  return {
    id: layer.id,
    groups: layer.groups.map(id => ({ id, opacity: 1, blendMode: "normal" })),
    segments: [
      { kind: "move", to: [x, y] },
      { kind: "line", to: [x + width, y] },
      { kind: "line", to: [x + width, y + height] },
      { kind: "line", to: [x, y + height] },
      { kind: "close" },
    ],
    fill: { kind: "solid", color: layer.rgba.map(value => value / 255) },
  };
}

(globalThis as any).openVectorTransformFixture = async (fixture: Fixture, rebind: boolean) => {
  const [width, height] = fixture.viewport;
  const digest = (text: string) => windowResourceTextDigest([text]);
  const bytes = new TextEncoder();
  const prefix = "framework.scene.canvas2d.";
  const windowId = "window";
  const surfaceKey = "scene";
  const rasterSources = "[]";
  const original = fixture.layers.map(layerRecord);
  const stable = JSON.stringify(original);
  const layersHash = digest(stable);
  const calls: Pointer[] = [];
  const dispatchRevisions: number[] = [];
  const requests: string[] = [];
  const store = new UiDocumentStore(1 as any);
  const host = document.createElement("div");
  host.style.cssText = "width:" + width + "px;height:" + height + "px";
  const style = document.createElement("style");
  style.textContent = ".semio-canvas-2d-host,.semio-canvas-2d-host > div,.semio-canvas-2d-host canvas {width:" + width + "px!important;height:" + height + "px!important;display:block}";
  document.head.append(style);
  document.body.append(host);

  const root = createRoot(host);
  const setFormPage = (resource: string) => { requests.push(resource); };
  const treeContext = { bodyKey: "body", openStates: {}, setOpen() {}, reportWindows() {}, setFormPage };
  const context = { store, onAction: (action: Pointer) => { calls.push(action); } };
  let observed: SceneState | undefined;
  const ObservedCanvas = (props: any) => {
    observed = props.node.canvas2d;
    return createElement(Canvas2dHost, props);
  };
  const retire = registerComponentSceneHostV1("canvas-2d", () => ObservedCanvas);

  function record(id: number, key: string, children: number[], component: unknown) {
    return { id, key, children, component, disabled: false, accessibility: {}, bindings: [] };
  }

  let revision = 0;
  function put(layers: string, activeLane: number, frame: string | null) {
    const texts = [layers, rasterSources];
    const lanes = ["layers", "rasterSources"];
    const refs = texts.map((text, index) => ({ lane: lanes[index], bytes: bytes.encode(text).length, hash: digest(text) }));
    const nodes = [];
    for (const [index, ref] of refs.entries()) {
      const owner = digest(windowId + "\0" + surfaceKey + "/" + prefix + ref.lane + "/0");
      const key = WINDOW_RESOURCE.prefix + owner + "." + ref.hash + "." + ref.bytes;
      const rootId = 2 + index;
      const page = 4 + index;
      const leaf = 6 + index;
      nodes.push(record(rootId, prefix + ref.lane, [page], { type: "container" }));
      nodes.push(record(page, key + ".1", activeLane === index ? [leaf] : [], { type: "container" }));
      if (activeLane === index) nodes.push(record(leaf, "c0", [], { type: "text", value: texts[index] }));
    }

    const children = [2, 3];
    if (frame !== null) {
      children.push(8);
      nodes.push(record(8, prefix + "overlayLayers", [9], { type: "container" }));
      nodes.push(record(9, "c0", [], { type: "text", value: bytes.encode(frame).length + "\n" + frame }));
    }
    const spine = { cameraX: width / 2, cameraY: height / 2, zoom: 1, layersJson: "[]", lanes: refs };
    const surface = record(1, surfaceKey, children, { type: "surface", kind: "canvas-2d", docSchema: "canvas-2d@1", doc: { bytes: scenePacket(spine) } });
    nodes.push(surface);
    const routeRevision = ++revision;
    store.loadSnapshot({ surface: 1, root: 1, layoutEpoch: 0n, revision: routeRevision, nodes } as any);
    const frameContext = rebind ? { ...context, onAction: (action: Pointer) => {
      calls.push(action);
      dispatchRevisions.push(routeRevision);
    } } : context;
    root.render(createElement(GuestDocumentWindowContext.Provider, { value: windowId },
      createElement(TreeWindowContext.Provider, { value: treeContext as any }, createElement(SurfaceView, { record: surface, context: frameContext } as any))));
  }

  function pointerTrace() {
    return calls.filter(call => call.action.startsWith("canvasPointer")).map(call => ({
      action: call.action,
      world: [call.args.worldX, call.args.worldY],
      cancelled: call.args.cancelled ?? false,
    }));
  }

  function pixels() {
    const canvas = host.querySelector("canvas");
    if (!canvas || canvas.width !== width || canvas.height !== height) throw Error("missing canvas at expected viewport");
    const context = canvas.getContext("2d");
    if (!context) throw Error("missing canvas context");
    const pixel = ([x, y]: Point) => [...context.getImageData(x, y, 1, 1).data];
    return { background: pixel([4, 4]), samples: fixture.samples.map(sample => pixel(sample.point)) };
  }

  const nextPaint = () => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
  async function waitFor(scene: () => boolean, label: string) {
    for (let attempt = 0; attempt < 120; attempt++) {
      if (scene()) { await nextPaint(); return; }
      await nextPaint();
    }
    throw Error(label + ": " + JSON.stringify({ observed, requests, trace: pointerTrace() }));
  }

  function transform(target: Point) {
    return [1, 0, 0, 1, target[0] - fixture.drag.press[0], target[1] - fixture.drag.press[1]];
  }

  const utilities = [{ id: "meta:utility", role: "meta", utility: "select" }];
  function frameAt(target?: Point, hash = layersHash) {
    const patches = target ? [{ id: fixture.drag.target, transform: transform(target) }] : [];
    return JSON.stringify({ kind: "canvas-frame-v1", baseHash: hash, leading: utilities, patches, trailing: [] });
  }

  const initialFrame = frameAt();
  put(stable, 0, initialFrame);
  await nextPaint();
  put(stable, 1, initialFrame);
  await waitFor(() => observed?.canvasFrame?.overlayText === initialFrame && observed?.layersJson === stable, "initial paired frame");

  (globalThis as any).vectorTransformFixture = {
    observe() {
      return { ...pixels(), frameHash: observed?.canvasFrame?.baseHash, layers: JSON.parse(observed?.layersJson ?? "[]"), stable: observed?.layersJson === stable, trace: pointerTrace(), dispatchRevisions };
    },
    async preview(target: Point) {
      const frame = frameAt(target);
      put(stable, -1, frame);
      await waitFor(() => observed?.canvasFrame?.overlayText === frame && observed?.layersJson === stable, "retained preview");
    },
    async cancel() {
      put(stable, -1, initialFrame);
      await waitFor(() => observed?.canvasFrame?.overlayText === initialFrame && observed?.layersJson === stable, "restored authored frame");
    },
    async commit(target: Point) {
      const committed = JSON.stringify(original.map(layer => layer.id === fixture.drag.target ? { ...layer, transform: transform(target) } : layer));
      const frame = frameAt(undefined, digest(committed));
      put(committed, 0, frame);
      await nextPaint();
      put(committed, 1, frame);
      await waitFor(() => observed?.canvasFrame?.overlayText === frame && observed?.layersJson === committed, "new committed pair");
    },
    close() {
      root.unmount();
      retire();
      host.remove();
      style.remove();
    },
  };
};
