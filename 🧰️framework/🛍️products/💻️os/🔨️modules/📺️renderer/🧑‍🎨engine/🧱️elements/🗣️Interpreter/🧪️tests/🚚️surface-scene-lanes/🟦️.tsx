import type { UiNodeRecord } from "@semio-tech/framework";
import { inspectScenePage } from "../../🚚️surface-scene-lanes/🟦️.ts";
import sealedPages from "./🔣️sealed-page.json" with { type: "json" };
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react/source";
import { surfaceKindSceneFromLanes } from "../../🔌️surface-bridge/🟦️.tsx";
import { loadWorld3dSceneLanesFixture, loadCanvas2dSceneLanesFixture, loadBoard2dSceneLanesFixture, loadPaint2dSceneLanesFixture, loadSceneTableLanesFixture, loadTextEditorLanesFixture, loadGraphSceneLanesFixture } from "@semio-tech/ui/testing/fixtures";
import { findSceneLaneResources, SceneLaneResourceReader } from "../../🚚️surface-scene-lanes/📥️resources/🟦️.ts";
import { parseWindowResourcePage, windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { useSceneResourceTexts } from "../../🚚️surface-scene-lanes/⚛️receive/🟦️.ts";
import { GuestDocumentWindowContext, LocalDocumentWindowContext } from "../../🧭️local-document-owner/🟦️.ts";
import { TreeWindowContext } from "../../🪟️tree-windows/🟦️.ts";
import { act, cleanup, render, renderHook } from "@testing-library/react";
import { registerComponentSceneHostV1 } from "../../🗺️element-host-registry/🟦️.ts";
import heldFixture from "./🔣️held-scene.json" with { type: "json" };
import rasterReplacement from "./🔣️raster-replacement.json" with { type: "json" };
import contentFixture from "../../../../../../../../../🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🧫️fixtures/🧊️content.json" with { type: "json" };
import { sceneContentFrames, SceneContentStore } from "../../🚚️surface-scene-lanes/🧊️content/🟦️.ts";
import { WINDOW_RESOURCE, windowResourceOwner } from "@semio-tech/ui-contract/window-resource";
import { createElement, useEffect, type ReactNode } from "../../../⚛️react-port/🟦️.ts";
import resourceFixture from "./🔣️resources.json" with { type: "json" };
import segmentRouting from "./🔣️segment-routing.json" with { type: "json" };
import stalledAttempt from "./🔣️stalled-attempt.json" with { type: "json" };
type TestSource = { readonly url: string };
type HeldStep = { readonly shows: string | null; readonly busy: boolean; readonly advanceMilliseconds?: number; readonly cancel?: boolean; readonly restart?: boolean; readonly retry?: boolean; readonly cancelled?: boolean; readonly almost?: boolean; readonly failed?: boolean; readonly stalled?: boolean; readonly received?: number };
const heldCases: readonly { readonly name: string; readonly steps: readonly HeldStep[] }[] = heldFixture.cases;

/** 🚚️ The React half of the world-3d paged scene carrier's laws, read from the SAME language-neutral
 * declaration the Rust producer is pinned against
 * (`🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🚚️world3d-scene-lanes/🔣️.json`). */
export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: any, source: TestSource): Promise<void> {
  const { nodeGraphSurfaceLaneTexts, nodeGraphSceneFromLanes, UiDocumentStore, UiNodeView, surfaceSceneLaneCache, utf8ByteLength, world3dSurfaceLaneTexts, canvas2dSurfaceLaneTexts, board2dSurfaceLaneTexts, paint2dSurfaceLaneTexts, world3dSceneFromLanes, canvas2dSceneFromLanes, board2dSceneFromLanes, paint2dSceneFromLanes, WORLD3D_SCENE_LANES, NODE_GRAPH_SCENE_LANES, CANVAS2D_SCENE_LANES, BOARD2D_SCENE_LANES, PAINT2D_SCENE_LANES, WORLD3D_SCENE_LANE_KEY_PREFIX, world3dSceneLaneForBodyKey, surfaceKindSceneLanes } = dependencies;
  const { describe, expect, it } = vitest;
  void source;

  const contract = await loadWorld3dSceneLanesFixture();
  const canvas2dContract = await loadCanvas2dSceneLanesFixture();
  const board2dContract = await loadBoard2dSceneLanesFixture();
  const paint2dContract = await loadPaint2dSceneLanesFixture();
  const tableContract = await loadSceneTableLanesFixture();
  const textEditorContract = await loadTextEditorLanesFixture();

  type AnyRecord = Record<string, any>;

  const TEST_STYLE = { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" };
  const TEST_ACCESSIBILITY = { label: null, description: null, live: "off", shortcut: null, hidden: false };

  function node(id: number, key: string, component: AnyRecord, children: readonly number[] = []): AnyRecord {
    return { id, key, component, layout: { kind: "leaf", width: "hug", height: "hug" }, style: TEST_STYLE, activity: "idle", disabled: false, transition: null, accessibility: TEST_ACCESSIBILITY, bindings: [], menu: null, children: [...children] };
  }

  function container(id: number, key: string, children: readonly number[]): AnyRecord {
    return node(id, key, { type: "container", role: "plain", label: null, description: null, required: null, error: null, defaultOpen: null, dropOverlay: null }, children);
  }

  function textLeaf(id: number, key: string, value: string): AnyRecord {
    return node(id, key, { type: "text", value, emphasize: null, dataAttributes: null });
  }

  /** 🧩️ Rebuilds the exact carrier the Rust `paged_text_carrier` publishes: `leafBytes`-capped text
   * leaves under a balanced `childrenMax`-ary tree of page containers, rooted at the lane's key. */
  function carrier(nextId: { value: number }, rootKey: string, payload: string): { readonly records: AnyRecord[]; readonly rootId: number } {
    const { leafBytes, childrenMax, packChunks } = contract.carrier;
    const records: AnyRecord[] = [];
    let level: number[] = [];
    const slices: string[] = [];
    for (let start = 0; start < payload.length || slices.length === 0; start += leafBytes) {
      slices.push(payload.slice(start, start + leafBytes));
      if (start + leafBytes >= payload.length) break;
    }
    const pack = packChunks ?? 1;
    for (let offset = 0; offset < slices.length; offset += pack) {
      const group = slices.slice(offset, offset + pack);
      const id = nextId.value++;
      const attributes: Record<string, string> = {};
      for (let index = 1; index < group.length; index += 1) attributes[String(index).padStart(2, "0")] = group[index]!;
      const leaf = textLeaf(id, `c${level.length}`, group[0]!);
      if (Object.keys(attributes).length > 0) leaf.component.dataAttributes = attributes;
      records.push(leaf);
      level.push(id);
    }
    let generation = 0;
    while (level.length > childrenMax) {
      const next: number[] = [];
      for (let start = 0; start < level.length; start += childrenMax) {
        const id = nextId.value++;
        records.push(container(id, `p${generation}-${next.length}`, level.slice(start, start + childrenMax)));
        next.push(id);
      }
      level = next;
      generation += 1;
    }
    const rootId = nextId.value++;
    records.push(container(rootId, rootKey, level));
    return { records, rootId };
  }

  function scenePageCarrier(nextId: { value: number }, rootKey: string, payload: string) {
    const built = carrier(nextId, rootKey, payload);
    const leaves = built.records.filter(record => record.component.type === "text");
    leaves.at(-1)!.key = `framework.resource.complete.${leaves.length}`;
    return built;
  }

  /** 🗺️ One world-3d surface node with a carrier per lane, loaded into a real `UiDocumentStore`. */
  function surfaceWithLanes(laneTexts: Readonly<Record<string, string>>, kind = "world-3d", docSchema: string = contract.schema): { readonly store: any; readonly record: AnyRecord } {
    const nextId = { value: 1 };
    const records: AnyRecord[] = [];
    const children: number[] = [];
    for (const [key, payload] of Object.entries(laneTexts)) {
      const overlay = [...WORLD3D_SCENE_LANES, ...CANVAS2D_SCENE_LANES].some((lane: any) => lane.bodyKey === key && lane.overlay);
      const built = carrier(nextId, key, overlay ? `${new TextEncoder().encode(payload).length}\n${payload}` : payload);
      records.push(...built.records);
      children.push(built.rootId);
    }
    const surface = node(0, "viewport", { type: "surface", kind, docSchema, doc: { bytes: [] }, bindings: [] }, children);
    const store = new UiDocumentStore("s");
    store.loadSnapshot({ surface: "s", revision: 0, root: 0, nodes: [surface, ...records], layoutEpoch: 0n });
    return { store, record: surface };
  }

  describe("world-3d paged scene carrier", () => {
    it("routes and reassembles a large Icon request lane", () => {
      const request = JSON.stringify({ assetUrl: `data:model/gltf-binary;base64,${"QUJD".repeat(32_768)}`, format: "svg" });
      const lane = surfaceKindSceneLanes("icon-render")?.[0];
      expect(lane?.bodyKey).toBe("framework.scene.icon-render.request");
      const assembled = surfaceKindSceneFromLanes("icon-render", { requestJson: "", lanes: [] }, new Map([[lane!.bodyKey, request]]));
      expect(assembled.requestJson).toBe(request);
    });
    const resourceKey = (segment: typeof resourceFixture.segments[number]) => `framework.resource.v1.${segment.owner}.${segment.digest}.${segment.bytes}`;

    it("authenticates addressed scene segments and publishes the exact lane only after every page", () => {
      const { window, surface, bodyKey, ref, segments, firstPage } = resourceFixture;
      const lane = WORLD3D_SCENE_LANES.find((entry: any) => entry.bodyKey === bodyKey)!;
      const markers = segments.map((segment, index) => container(index + 2, `${resourceKey(segment)}.1`, []));
      const record = node(0, surface, { type: "surface", kind: "world-3d", docSchema: contract.schema, doc: { bytes: [] }, bindings: [] }, [1]);
      const nodes = [record, container(1, bodyKey, [2, 3]), ...markers];
      const store = new UiDocumentStore("s");
      store.loadSnapshot({ surface: "s", revision: 0, root: 0, nodes, layoutEpoch: 0n });
      const scan = (windowId: string, declared = ref) => findSceneLaneResources(record as any, store.getState(), [declared], [lane], windowId);
      expect(scan("other-window")).toEqual([]);
      const [plan] = scan(window);
      expect(plan?.segments.map(({ page }) => page.resource.bytes)).toEqual([131074, 5]);
      const verify = (declared = ref) => {
        const [plan] = scan(window, declared);
        const reader = new SceneLaneResourceReader(plan!);
        const first = firstPage.scalar.repeat(firstPage.repeat);
        expect(reader.requests.map(page => [page.resource.key, page.index])).toEqual(plan!.segments.map(segment => [segment.page.resource.key, 1]));
        expect(reader.accept(plan!.segments[0]!.page, first)).toBe(true);
        expect(reader.text).toBeUndefined();
        const second = { resource: plan!.segments[0]!.page.resource, index: 2 };
        expect(reader.accept(second, "è")).toBe(false);
        expect(reader.accept(second, segments[0]!.pages[1]!)).toBe(true);
        expect(reader.text).toBeUndefined();
        expect(reader.accept(plan!.segments[1]!.page, segments[1]!.pages[0]!)).toBe(true);
        expect(reader.request).toBeUndefined();
        return reader.text;
      };
      const full = firstPage.scalar.repeat(firstPage.repeat) + "ä🧱x";
      expect(Buffer.byteLength(full, "utf8")).toBe(ref.bytes);
      expect(verify()).toBe(full);
      expect(verify({ ...ref, hash: "0000000000000000" })).toBeUndefined();
    });

    it("routes reverse-arriving scene segments with linear key lookups", () => {
      const row = segmentRouting;
      const texts = Array.from({ length: row.count }, (_, index) => row.token + index + ",");
      let keyReads = 0;
      const segments = texts.map(text => {
        const parsed = parseWindowResourcePage(`framework.resource.v1.${"0".repeat(16)}.${windowResourceTextDigest([text])}.${Buffer.byteLength(text)}.1`)!;
        const resource = { ...parsed.resource, get key() { keyReads += 1; return parsed.resource.key; } };
        return { carrier: {} as never, page: { resource, index: 1 }, generation: 0 };
      });
      const expected = texts.join("");
      const bytes = Buffer.byteLength(expected);
      const reader = new SceneLaneResourceReader({ bodyKey: "lane", ref: { lane: "instances", bytes, hash: windowResourceTextDigest(texts) }, segments });
      const indexes = Array.from(segments.keys());
      if (row.order === "reverse") indexes.reverse();
      let received = 0;
      for (const index of indexes) {
        expect(reader.accept(segments[index]!.page, texts[index]!)).toBe(true);
        received += Buffer.byteLength(texts[index]!);
        expect(reader.completedBytes).toBe(received);
      }
      expect(reader.text).toBe(expected);
      expect(reader.request).toBeUndefined();
      expect(keyReads).toBeLessThanOrEqual(row.count * row.maxKeyReadsPerSegment);
    });

    it("asks only for the segments whose text it does not hold yet", () => {
      const resource = (text: string) => parseWindowResourcePage(`framework.resource.v1.${"0".repeat(16)}.${windowResourceTextDigest([text])}.${Buffer.byteLength(text)}.1`)!.resource;
      const lane = (texts: readonly string[]) => ({ bodyKey: "lane", ref: { lane: "instances", bytes: 0, hash: windowResourceTextDigest(texts) }, segments: texts.map((text) => ({ carrier: {} as any, page: { resource: resource(text), index: 1 } })) });
      const held = new Map<string, string>();
      const read = (texts: readonly string[]) => {
        const reader = new SceneLaneResourceReader(lane(texts) as any, held);
        const asked: string[] = [];
        for (let request = reader.request; request; request = reader.request) {
          const text = texts.find((text) => resource(text).key === request!.resource.key)!;
          asked.push(text);
          expect(reader.accept(request, text)).toBe(true);
        }
        return { asked, text: reader.text };
      };
      expect(read(["one,", "two,", "three"])).toEqual({ asked: ["one,", "two,", "three"], text: "one,two,three" });
      expect(read(["one,", "2,", "three"])).toEqual({ asked: ["2,"], text: "one,2,three" });
      expect(read(["one,", "2,", "three"])).toEqual({ asked: [], text: "one,2,three" });
      expect([...held.values()]).toEqual(["one,", "2,", "three"]);
    });

    it("asks for every missing segment at once, serves a guest that sends one per render, and clears the requests on transfer or unmount", () => {
      const { window, surface, bodyKey, ref, segments, firstPage } = resourceFixture;
      const lane = WORLD3D_SCENE_LANES.find((entry: any) => entry.bodyKey === bodyKey)!;
      const record = node(0, surface, { type: "surface", kind: "world-3d", docSchema: contract.schema, doc: { bytes: [] }, bindings: [] }, [1]);
      const firstText = firstPage.scalar.repeat(firstPage.repeat);
      const store = new UiDocumentStore("s");
      const requests: Array<[string, number]> = [];
      let guestWindow = window;
      const wrapper = ({ children }: { children: ReactNode }) => createElement(
        LocalDocumentWindowContext.Provider,
        { value: "spawned-host-window" },
        createElement(GuestDocumentWindowContext.Provider, { value: guestWindow },
        createElement(TreeWindowContext.Provider, {
          value: { bodyKey, openStates: {}, setOpen: () => undefined, reportWindows: () => undefined, setFormPage: (key, page) => requests.push([key, page]) },
        }, children)),
      );
      function publish(revision: number, segmentIndex: number, page: number, text: string) {
        const nextId = { value: 2 };
        const records = [record];
        const markers = segments.map((segment, index) => {
          if (index !== segmentIndex) {
            const id = nextId.value++;
            records.push(container(id, `${resourceKey(segment)}.1`, []));
            return id;
          }
          const built = scenePageCarrier(nextId, `${resourceKey(segment)}.${page}`, text);
          records.push(...built.records);
          return built.rootId;
        });
        records.push(container(1, bodyKey, markers));
        store.loadSnapshot({ surface: "s", revision, root: 0, nodes: records, layoutEpoch: 0n });
      }
      const first = resourceKey(segments[0]!);
      const second = resourceKey(segments[1]!);
      publish(0, 0, 1, firstText);
      const hook = renderHook(() => useSceneResourceTexts(record as any, store, [ref], [lane]), { wrapper });
      expect(hook.result.current.texts.size).toBe(0);
      expect(hook.result.current.progress?.received).toBe(firstPage.repeat);
      expect(requests).toEqual([[first, 2], [second, 1]]);
      act(() => publish(1, 0, 2, segments[0]!.pages[1]!));
      hook.rerender();
      expect(requests).toEqual([[first, 2], [second, 1], [first, 0]]);
      expect(hook.result.current.texts.size).toBe(0);
      act(() => publish(2, 1, 1, segments[1]!.pages[0]!));
      hook.rerender();
      expect(hook.result.current.texts.get(bodyKey)).toBe(firstText + "ä🧱x");
      expect(requests.at(-1)).toEqual([second, 0]);
      guestWindow = "different-window";
      hook.rerender();
      expect(hook.result.current.texts.size).toBe(0);
      guestWindow = window;
      hook.rerender();
      expect(hook.result.current.texts.size).toBe(0);
      act(() => publish(3, 0, 1, firstText));
      hook.rerender();
      act(() => publish(4, 0, 2, segments[0]!.pages[1]!));
      hook.rerender();
      act(() => publish(5, 1, 1, segments[1]!.pages[0]!));
      hook.rerender();
      expect(hook.result.current.texts.get(bodyKey)).toBe(firstText + "ä🧱x");
      const inlineIds = { value: 1 };
      const inline = carrier(inlineIds, bodyKey, firstText + "ä🧱x");
      record.children = [inline.rootId];
      act(() => store.loadSnapshot({ surface: "s", revision: 6, root: 0, nodes: [record, ...inline.records], layoutEpoch: 0n }));
      hook.rerender();
      expect(hook.result.current.texts.size).toBe(0);
      record.children = [1];
      act(() => publish(7, 0, 1, firstText));
      hook.rerender();
      expect(hook.result.current.texts.get(bodyKey)).toBe(firstText + "ä🧱x");
      hook.unmount();
      const asked = requests.length;
      const again = renderHook(() => useSceneResourceTexts(record as any, store, [ref], [lane]), { wrapper });
      expect(again.result.current.texts.size).toBe(0);
      expect(requests.slice(asked)).toEqual([[first, 2], [second, 1]]);
      act(() => store.loadSnapshot({ surface: "s", revision: 8, root: 0, nodes: [record, container(1, bodyKey, [])], layoutEpoch: 0n }));
      again.rerender();
      expect(requests.slice(-2)).toEqual([[first, 2], [second, 1]]);
      const corruptInline = carrier({ value: 1 }, bodyKey, firstText + "ä🧱y");
      record.children = [corruptInline.rootId];
      act(() => store.loadSnapshot({ surface: "s", revision: 9, root: 0, nodes: [record, ...corruptInline.records], layoutEpoch: 0n }));
      again.rerender();
      expect(requests.slice(-2)).toEqual([[first, 2], [second, 1]]);
      record.children = [inline.rootId];
      act(() => store.loadSnapshot({ surface: "s", revision: 10, root: 0, nodes: [record, ...inline.records], layoutEpoch: 0n }));
      again.rerender();
      expect(requests.slice(-2)).toEqual([[first, 0], [second, 0]]);
      expect(again.result.current.progress).toBeUndefined();
      again.unmount();
      record.children = [1];
      publish(3, 0, 1, firstText);
      const cancelled = renderHook(() => useSceneResourceTexts(record as any, store, [ref], [lane]), { wrapper });
      cancelled.unmount();
      expect(requests.slice(-4)).toEqual([[first, 2], [second, 1], [first, 0], [second, 0]]);
    });

    it("takes pages that arrive together or in any order, each window asking for its own", () => {
      const { window, surface, bodyKey, ref, segments, firstPage } = resourceFixture;
      const lane = WORLD3D_SCENE_LANES.find((entry: any) => entry.bodyKey === bodyKey)!;
      const record = node(0, surface, { type: "surface", kind: "world-3d", docSchema: contract.schema, doc: { bytes: [] }, bindings: [] }, [1]);
      const whole = firstPage.scalar.repeat(firstPage.repeat) + "ä🧱x";
      const markers = (revision: number, texts: readonly (string | undefined)[], pages: readonly number[]) => {
        const nextId = { value: 2 };
        const records = [record];
        const children = segments.map((segment, index) => {
          if (texts[index] === undefined) {
            const id = nextId.value++;
            records.push(container(id, `${resourceKey(segment)}.1`, []));
            return id;
          }
          const built = scenePageCarrier(nextId, `${resourceKey(segment)}.${pages[index]}`, texts[index]!);
          records.push(...built.records);
          return built.rootId;
        });
        records.push(container(1, bodyKey, children));
        return { surface: "s", revision, root: 0, nodes: records, layoutEpoch: 0n };
      };
      const open = (guestWindow: string) => {
        const store = new UiDocumentStore("s");
        const asked = new Map<string, number>();
        const wrapper = ({ children }: { children: ReactNode }) => createElement(GuestDocumentWindowContext.Provider, { value: guestWindow },
          createElement(TreeWindowContext.Provider, { value: { bodyKey, openStates: {}, setOpen: () => undefined, reportWindows: () => undefined, setFormPage: (key: string, page: number) => (page === 0 ? asked.delete(key) : asked.set(key, page)) } }, children));
        store.loadSnapshot(markers(0, [], []));
        return { store, asked, hook: renderHook(() => useSceneResourceTexts(record as any, store, [ref], [lane]), { wrapper }) };
      };
      const here = open(window);
      const other = open("another-window");
      expect([...here.asked]).toEqual([[resourceKey(segments[0]!), 1], [resourceKey(segments[1]!), 1]]);
      expect([...other.asked]).toEqual([]);
      act(() => here.store.loadSnapshot(markers(1, [undefined, segments[1]!.pages[0]], [1, 1])));
      here.hook.rerender();
      expect([...here.asked]).toEqual([[resourceKey(segments[0]!), 1]]);
      act(() => here.store.loadSnapshot(markers(2, [firstPage.scalar.repeat(firstPage.repeat), segments[1]!.pages[0]], [1, 1])));
      here.hook.rerender();
      expect([...here.asked]).toEqual([[resourceKey(segments[0]!), 2]]);
      act(() => here.store.loadSnapshot(markers(3, [segments[0]!.pages[1], segments[1]!.pages[0]], [2, 1])));
      here.hook.rerender();
      expect(here.hook.result.current.texts.get(bodyKey)).toBe(whole);
      expect([...here.asked]).toEqual([]);
      expect(other.hook.result.current.texts.size).toBe(0);
      here.hook.unmount();
      other.hook.unmount();
    });

    it("mirrors the language-neutral lane declaration exactly", () => {
      expect(WORLD3D_SCENE_LANE_KEY_PREFIX).toBe(contract.laneKeyPrefix);
      expect(WORLD3D_SCENE_LANES).toEqual(contract.lanes);
      for (const lane of contract.lanes) {
        expect(lane.bodyKey).toBe(`${contract.laneKeyPrefix}${lane.lane}`);
        expect(world3dSceneLaneForBodyKey(lane.bodyKey)).toEqual(lane);
      }
      expect(world3dSceneLaneForBodyKey("puzzle3d-main-top")).toBeUndefined();
    });

    it("reassembles a spine and its lane carriers back into the scene the host reads", () => {
      const { spine, laneTexts, assembled } = contract.roundTrip;
      const collected = new Map<string, string>(Object.entries(laneTexts));
      expect(world3dSceneFromLanes(spine, collected)).toEqual({ ...assembled, lanes: spine.lanes });
      expect(surfaceKindSceneFromLanes("world-3d", spine, collected)).toEqual({ ...assembled, lanes: spine.lanes });
    });

    it("walks each lane's retained carrier back to its exact payload", () => {
      const { spine, laneTexts, assembled } = contract.roundTrip;
      surfaceSceneLaneCache.clear();
      const { store, record } = surfaceWithLanes(laneTexts);
      const collected = world3dSurfaceLaneTexts(record, store.getState(), spine.lanes);
      expect(Object.fromEntries(collected)).toEqual(laneTexts);
      expect(world3dSceneFromLanes(spine, collected)).toEqual({ ...assembled, lanes: spine.lanes });
    });

    it("pages one oversized lane instead of faulting, and still reproduces it byte-exactly", () => {
      const { lane, unit, repeat, payloadBytes, expectedLeaves, expectedLeafDepth } = contract.paging;
      const payload = unit.repeat(repeat);
      expect(utf8ByteLength(payload)).toBe(payloadBytes);
      const declared = WORLD3D_SCENE_LANES.find((entry: any) => entry.lane === lane)!;
      surfaceSceneLaneCache.clear();
      const { store, record } = surfaceWithLanes({ [declared.bodyKey]: payload });
      const state = store.getState();
      const root = state.nodes.get(record.children[0]);
      let leaves = 0;
      let leafDepth = 0;
      const walk = (id: number, depth: number): void => {
        const current = state.nodes.get(id);
        if (!current) return;
        expect(current.children.length).toBeLessThanOrEqual(contract.carrier.childrenMax);
        if (current.component.type === "text") {
          leaves += 1;
          leafDepth = Math.max(leafDepth, depth);
          expect(utf8ByteLength(current.component.value)).toBeLessThanOrEqual(contract.carrier.leafBytes);
        }
        for (const child of current.children) walk(child, depth + 1);
      };
      for (const child of root.children) walk(child, 1);
      expect(leaves).toBe(expectedLeaves);
      expect(leafDepth).toBe(expectedLeafDepth);
      const collected = world3dSurfaceLaneTexts(record, state, [{ lane, bytes: payloadBytes, hash: "0000000000000000" }]);
      expect(collected.get(declared.bodyKey)).toBe(payload);
    });

    it("keeps the last complete text for a lane that has not finished arriving", () => {
      const declared = WORLD3D_SCENE_LANES.find((entry: any) => entry.lane === "instances")!;
      const complete = "[{\"id\":\"a\"},{\"id\":\"b\"}]";
      surfaceSceneLaneCache.clear();
      const first = surfaceWithLanes({ [declared.bodyKey]: complete });
      const settled = world3dSurfaceLaneTexts(first.record, first.store.getState(), [{ lane: "instances", bytes: utf8ByteLength(complete), hash: "aaaaaaaaaaaaaaaa" }]);
      expect(settled.get(declared.bodyKey)).toBe(complete);
      const partial = surfaceWithLanes({ [declared.bodyKey]: "[{\"id\":\"a\"}" });
      const arriving = world3dSurfaceLaneTexts(partial.record, partial.store.getState(), [{ lane: "instances", bytes: 999, hash: "bbbbbbbbbbbbbbbb" }]);
      expect(arriving.has(declared.bodyKey)).toBe(false);
      const sameHash = world3dSurfaceLaneTexts(partial.record, partial.store.getState(), [{ lane: "instances", bytes: utf8ByteLength(complete), hash: "aaaaaaaaaaaaaaaa" }]);
      expect(sameHash.get(declared.bodyKey)).toBe(complete);
      surfaceSceneLaneCache.clear();
      const cold = world3dSurfaceLaneTexts(partial.record, partial.store.getState(), [{ lane: "instances", bytes: 999, hash: "bbbbbbbbbbbbbbbb" }]);
      expect(cold.has(declared.bodyKey)).toBe(false);
    });

    it("reassembles a Nakagin-scale multi-lane carrier without dropping a leaf", () => {
      const instances = Array.from(
        { length: 720 },
        (_, index) => `{"id":"capsule-${String(index).padStart(4, "0")}","meshId":"box","position":[${index},0,0],"rotation":[0,0,0,1],"scale":[1,1,1]}`,
      ).join(",");
      const vortices = Array.from({ length: 80 }, (_, index) => `{"id":"vortex-${index}","position":[0,${index},0],"strength":1}`).join(",");
      const laneTexts: Record<string, string> = {
        "framework.scene.world3d.meshes": "[{\"id\":\"box\",\"kind\":\"box\"}]",
        "framework.scene.world3d.instances": `[${instances}]`,
        "framework.scene.world3d.selection": "{\"method\":\"rectangle\",\"mode\":\"replace\",\"ids\":[],\"hoveredId\":null}",
        "framework.scene.world3d.vortices": `[${vortices}]`,
        "framework.scene.world3d.interaction": "{\"hoveredId\":null}",
      };
      const total = Object.values(laneTexts).reduce((sum, text) => sum + utf8ByteLength(text), 0);
      expect(total).toBeGreaterThan(contract.carrier.measuredFaultBytes);
      surfaceSceneLaneCache.clear();
      const { store, record } = surfaceWithLanes(laneTexts);
      const declared = Object.entries(laneTexts).map(([key, payload]) => {
        const lane = world3dSceneLaneForBodyKey(key)!;
        return { lane: lane.lane, bytes: utf8ByteLength(payload), hash: "nakagin-scale" };
      });
      const collected = world3dSurfaceLaneTexts(record, store.getState(), declared);
      expect(Object.fromEntries(collected)).toEqual(laneTexts);
      const spine = { cameraJson: "{}", meshesJson: "", instancesJson: "", selectionJson: "", lanes: declared };
      expect(world3dSceneFromLanes(spine, collected).instancesJson).toBe(laneTexts["framework.scene.world3d.instances"]);
    });

    it("a completed successor hash replaces the previous lane on the same surface node", () => {
      const declared = WORLD3D_SCENE_LANES.find((entry: any) => entry.lane === "instances")!;
      const forest = "[{\"id\":\"forest-0\"}]";
      const nakagin = "[{\"id\":\"capsule-0000\"},{\"id\":\"capsule-0001\"}]";
      surfaceSceneLaneCache.clear();
      const first = surfaceWithLanes({ [declared.bodyKey]: forest });
      expect(world3dSurfaceLaneTexts(first.record, first.store.getState(), [{ lane: "instances", bytes: utf8ByteLength(forest), hash: "forest-hash000000" }]).get(declared.bodyKey)).toBe(forest);
      const next = surfaceWithLanes({ [declared.bodyKey]: nakagin });
      const collected = world3dSurfaceLaneTexts({ ...next.record, id: first.record.id }, next.store.getState(), [{ lane: "instances", bytes: utf8ByteLength(nakagin), hash: "nakagin-hash00000" }]);
      expect(collected.get(declared.bodyKey)).toBe(nakagin);
    });

    it("a hover-only interaction change republishes only that lane", () => {
      const { spine, laneTexts, assembled } = contract.roundTrip;
      const hovered: Record<string, string> = { ...laneTexts, "framework.scene.world3d.interaction": "{\"hoveredId\":\"capsule-0001\"}" };
      const collected = new Map<string, string>(Object.entries(hovered));
      const next = world3dSceneFromLanes(spine, collected);
      expect(next.interactionJson).toBe(hovered["framework.scene.world3d.interaction"]);
      expect(next.instancesJson).toBe(assembled.instancesJson);
      expect(next.meshesJson).toBe(assembled.meshesJson);
      expect(next.selectionJson).toBe(assembled.selectionJson);
      const changed = Object.keys(hovered).filter((key) => hovered[key] !== (laneTexts as Record<string, string>)[key]);
      expect(changed).toEqual(["framework.scene.world3d.interaction"]);
    });

    it("counts lane bytes in UTF-8 so a non-ASCII payload still settles", () => {
      const payload = "[\"Nakagin Kapselturm — Grundriss\",\"日本\"]";
      const bytes = new TextEncoder().encode(payload).length;
      expect(utf8ByteLength(payload)).toBe(bytes);
      expect(utf8ByteLength("🧩")).toBe(4);
      const declared = WORLD3D_SCENE_LANES.find((entry: any) => entry.lane === "references")!;
      surfaceSceneLaneCache.clear();
      const { store, record } = surfaceWithLanes({ [declared.bodyKey]: payload });
      const collected = world3dSurfaceLaneTexts(record, store.getState(), [{ lane: "references", bytes, hash: "cccccccccccccccc" }]);
      expect(collected.get(declared.bodyKey)).toBe(payload);
    });

    /** 🚚️ The joint neither half's laws covered: a window body arrives at the shell as a `BuiltNode`
     * (`PluginRuntime`'s `projectOwnedUiSurface` read of the retained surface) and is loaded into the
     * per-window `UiDocumentStore` by `builtNodeToSnapshot` — the exact function `ShellHost`'s
     * `createBuiltNodeStoreCacheV1` calls — before `PagedSurfaceView` ever walks a lane. The suite
     * above loads hand-minted `UiNodeRecord`s straight into the store and so never crosses that
     * projection; the intake laws in `📃️UiDocumentStore/🧪️tests/🧪️typedwire` stop at the retained
     * surface and use UNPACKED 512-byte leaves. Nakagin is the first document that packs at all:
     * measured on the real guest (`nakagin_world3d_surface_fits_reconcile_node_cap`, 2026-09-10) its
     * `instances` lane is 55 154 B in FOUR `packChunks`-slice leaves, every other lane one leaf. */
    it("projects a Nakagin-scale packed window body through builtNodeToSnapshot into 180 assembled instances", async () => {
      const { builtNodeToSnapshot } = await import("../../../📃️UiDocumentStore/🟦️.tsx");
      const { leafBytes, packChunks } = contract.carrier;
      const kinds = ["capsule_J", "capsule_L", "capsule_p", "capsule_s", "capsule_slash", "capsule_backslash", "base", "bridge", "capital", "tambour", "tambour_first-storey", "tambour_last-storey"];
      const meshIdFor = (index: number) => `mesh:🧊️${kinds[index % kinds.length]}`;
      const instances = Array.from({ length: 180 }, (_, index) => ({
        disabled: false,
        id: `0189${String(index).padStart(4, "0")}-66f2-4544-98f0-b6f0c0615492`,
        label: `Capsule With Balcony J · cs_sl${index % 13}_d0_t_f${index % 7}_b_c${index % 3}`,
        meshId: meshIdFor(index),
        objectKind: "Capsule With Balcony J",
        position: [-23.45 + (index % 17) * 1.35, -12.55 + (index % 11) * 1.05, (index % 24) * 1.6417],
        rotation: [0, 0, 0.7071067811865475, 0.7071067811865475],
        scale: [1, 1, 1],
      }));
      const laneTexts: Record<string, string> = {
        "framework.scene.world3d.meshes": JSON.stringify([{ id: "box", kind: "box" }, { id: "vortex-marker", kind: "vortex-marker" }, ...kinds.map((kind) => ({ id: `mesh:🧊️${kind}`, url: `/mesh/🧊️${kind}.glb` }))]),
        "framework.scene.world3d.instances": JSON.stringify(instances),
        "framework.scene.world3d.selection": "{\"method\":\"rectangle\",\"mode\":\"replace\",\"ids\":[],\"granularity\":\"mesh\",\"selectionMode\":\"mesh\"}",
        "framework.scene.world3d.interaction": "{\"hoveredId\":null,\"gridFactor\":1}",
        "framework.scene.world3d.lod": "{\"gridFactor\":1,\"gridSnapEnabled\":false,\"showLodGrid\":true,\"automaticLod\":true,\"depthVariableLod\":false,\"manualLod\":1}",
        "framework.scene.world3d.environment": "{\"ambient\":{\"intensity\":1.15}}",
      };
      expect(utf8ByteLength(laneTexts["framework.scene.world3d.instances"]!)).toBeGreaterThan(contract.carrier.measuredFaultBytes / 2);

      const built = (key: string, component: AnyRecord, children: readonly AnyRecord[] = []): AnyRecord => ({ key, component, layout: { kind: "leaf", width: "hug", height: "hug" }, style: TEST_STYLE, activity: "idle", disabled: false, accessibility: TEST_ACCESSIBILITY, bindings: [], menu: null, children: [...children] });
      /** 🧩️ The exact tree `paged_text_carrier` publishes: `packChunks` `leafBytes`-slices per text
       * leaf (`value` plus ascending `dataAttributes`) under a `childrenMax`-ary page tree. */
      const builtCarrier = (rootKey: string, payload: string): AnyRecord => {
        const slices: string[] = [];
        for (let start = 0; start < payload.length || slices.length === 0; start += leafBytes) slices.push(payload.slice(start, start + leafBytes));
        let level: AnyRecord[] = [];
        for (let offset = 0; offset < slices.length; offset += packChunks) {
          const group = slices.slice(offset, offset + packChunks);
          const attributes: Record<string, string> = {};
          for (let index = 1; index < group.length; index += 1) attributes[String(index).padStart(2, "0")] = group[index]!;
          level.push(built(`c${level.length}`, { type: "text", value: group[0]!, emphasize: null, dataAttributes: Object.keys(attributes).length > 0 ? attributes : null }));
        }
        for (let generation = 0; level.length > contract.carrier.childrenMax; generation += 1) {
          const paged: AnyRecord[] = [];
          for (let start = 0; start < level.length; start += contract.carrier.childrenMax) paged.push(built(`p${generation}-${paged.length}`, { type: "container", role: "plain", label: null, description: null, required: null, error: null, defaultOpen: null, dropOverlay: null }, level.slice(start, start + contract.carrier.childrenMax)));
          level = paged;
        }
        return built(rootKey, { type: "container", role: "plain", label: null, description: null, required: null, error: null, defaultOpen: null, dropOverlay: null }, level);
      };

      const body = built("puzzle3d-main-perspective", { type: "surface", kind: "world-3d", docSchema: contract.schema, doc: { bytes: [] }, bindings: [] }, Object.entries(laneTexts).map(([key, payload]) => builtCarrier(key, world3dSceneLaneForBodyKey(key)!.overlay ? `${utf8ByteLength(payload)}\n${payload}` : payload)));
      const store = new UiDocumentStore("window:puzzle3d-main-perspective");
      store.loadSnapshot(builtNodeToSnapshot("window:puzzle3d-main-perspective", body as any));
      const state = store.getState();
      const record = state.nodes.get(state.root!)!;
      expect(record.component.type).toBe("surface");

      const declared = Object.entries(laneTexts).filter(([key]) => !world3dSceneLaneForBodyKey(key)!.overlay).map(([key, payload]) => ({ lane: world3dSceneLaneForBodyKey(key)!.lane, bytes: utf8ByteLength(payload), hash: `nakagin-${key.slice(-4)}` }));
      surfaceSceneLaneCache.clear();
      const collected = world3dSurfaceLaneTexts(record, state, declared);
      expect(Object.fromEntries(collected), "every declared lane must settle against its byte count — a leaf that drops its packed slices leaves the lane short and omitted").toEqual(laneTexts);
      const spine = { cameraJson: "{}", meshesJson: "", instancesJson: "", selectionJson: "", domainId: "puzzle3d.vortex", lanes: declared };
      const scene = world3dSceneFromLanes(spine, collected);
      const assembled = JSON.parse(scene.instancesJson) as { readonly meshId: string }[];
      expect(assembled).toHaveLength(180);
      const meshIds = new Set((JSON.parse(scene.meshesJson) as { readonly id: string }[]).map((mesh) => mesh.id));
      expect(assembled.filter((instance) => !meshIds.has(instance.meshId))).toEqual([]);

      const instancesRoot = state.nodes.get(record.children[Object.keys(laneTexts).indexOf("framework.scene.world3d.instances")]!)!;
      const leaves = (instancesRoot.children as readonly number[]).map((id: number) => state.nodes.get(id)! as AnyRecord).filter((child: AnyRecord) => child.component.type === "text");
      expect(leaves).toHaveLength(Math.ceil(Math.ceil(utf8ByteLength(laneTexts["framework.scene.world3d.instances"]!) / leafBytes) / packChunks));
      expect(leaves.every((packed: AnyRecord) => Object.keys(packed.component.dataAttributes ?? {}).length <= packChunks - 1)).toBe(true);
    });
  it("keeps a spine brush preview when no lane text arrives", () => {
      const preview = JSON.stringify({ targetVortexFullId: "seed-left-001:v0", objectKindId: "Capsule", origin: [0, 0, 0], orientation: [0, 0, 0, 1] });
      const assembled = world3dSceneFromLanes({ cameraJson: "{}", meshesJson: "", instancesJson: "", selectionJson: "{}", brushPreviewJson: preview }, new Map());
      expect(assembled.brushPreviewJson).toBe(preview);
    });

    it("does not clobber a spine brush preview with an empty leftover lane", () => {
      const preview = JSON.stringify({ targetVortexFullId: "seed-left-001:v0", objectKindId: "Capsule", origin: [0, 0, 0], orientation: [0, 0, 0, 1] });
      const declared = WORLD3D_SCENE_LANES.find((entry: any) => entry.lane === "brushPreview")!;
      expect(declared.optional).toBe(true);
      const assembled = world3dSceneFromLanes(
        { cameraJson: "{}", meshesJson: "", instancesJson: "", selectionJson: "{}", brushPreviewJson: preview },
        new Map([[declared.bodyKey, ""]]),
      );
      expect(assembled.brushPreviewJson).toBe(preview);
    });
  });

  describe("canvas-2d paged scene carrier", () => {
    it("resolves addressed canvas layers through all pages into the scene", () => {
      const lane = CANVAS2D_SCENE_LANES.find((entry: any) => entry.lane === "layers")!;
      const window = "bitmap-main";
      const surface = "bitmap-surface";
      const payload = JSON.stringify([{ id: "paint", data: "x".repeat(131072) }]);
      const bytes = new TextEncoder().encode(payload).length;
      const digest = windowResourceTextDigest([payload]);
      const owner = windowResourceTextDigest([window, "\0", surface + "/" + lane.bodyKey + "/0"]);
      const ref = { lane: lane.lane, bytes, hash: digest };
      const record = node(0, surface, { type: "surface", kind: "canvas-2d", docSchema: canvas2dContract.schema, doc: { bytes: [] }, bindings: [] }, [1]);
      const store = new UiDocumentStore("s");
      store.loadSnapshot({ surface: "s", revision: 0, root: 0, nodes: [record, container(1, lane.bodyKey, [2]), container(2, `framework.resource.v1.${owner}.${digest}.${bytes}.1`, [])], layoutEpoch: 0n });
      const scan = (windowId: string) => findSceneLaneResources(record as any, store.getState(), [ref], [lane], windowId);
      expect(scan("other-window")).toEqual([]);
      const [plan] = scan(window);
      expect(plan).toBeDefined();
      const reader = new SceneLaneResourceReader(plan!);
      expect(reader.accept(reader.request!, payload.slice(0, 131072))).toBe(true);
      expect(reader.text).toBeUndefined();
      expect(reader.accept(reader.request!, payload.slice(131072))).toBe(true);
      expect(reader.text).toBe(payload);
      const spine = { ...canvas2dContract.roundTrip.spine, lanes: [ref] };
      const scene = surfaceKindSceneFromLanes("canvas-2d", spine, new Map([[lane.bodyKey, reader.text!]]));
      expect(scene.layersJson === payload).toBe(true);
      expect(JSON.parse(scene.layersJson as string)).toEqual([{ id: "paint", data: "x".repeat(131072) }]);
    });

    it("mirrors the language-neutral canvas-2d lane declaration and walks the tool run trace lane back", () => {
      expect(CANVAS2D_SCENE_LANES).toEqual(canvas2dContract.lanes);
      const { spine, laneTexts, assembled } = canvas2dContract.roundTrip;
      surfaceSceneLaneCache.clear();
      const { store, record } = surfaceWithLanes(laneTexts, "canvas-2d", canvas2dContract.schema);
      const collected = canvas2dSurfaceLaneTexts(record, store.getState(), spine.lanes);
      expect(Object.fromEntries(collected)).toEqual(laneTexts);
      expect(world3dSurfaceLaneTexts(record, store.getState(), spine.lanes).size).toBe(0);
      expect(canvas2dSceneFromLanes(spine, collected)).toEqual({ ...assembled, lanes: spine.lanes });
      expect(surfaceKindSceneFromLanes("canvas-2d", spine, collected)).toEqual({ ...assembled, lanes: spine.lanes });
    });


    it("replaces a paged raster on the mounted host without changing the geometry", () => {
      const layers = CANVAS2D_SCENE_LANES.find((entry: any) => entry.lane === "layers")!;
      const raster = CANVAS2D_SCENE_LANES.find((entry: any) => entry.lane === "rasterSources")!;
      const layerText = JSON.stringify([
        { id: "meta:utility", role: "meta", rasterOwner: rasterReplacement.owner },
        { id: "image", image: { assetId: rasterReplacement.asset, width: 1, height: 1 } },
      ]);
      const baseline = JSON.stringify([[rasterReplacement.asset, rasterReplacement.baseline]]);
      const detail = JSON.stringify([[rasterReplacement.asset, rasterReplacement.detail + "A".repeat(WINDOW_RESOURCE.pageBytes + rasterReplacement.detailPadding)]]);
      const reference = (label: string, text: string) => ({ lane: label, bytes: utf8ByteLength(text), hash: windowResourceTextDigest([text]) });
      const [layerRef, baselineRef, detailRef] = [reference(layers.lane, layerText), reference(raster.lane, baseline), reference(raster.lane, detail)];
      const { window, surface } = rasterReplacement;
      const owner = windowResourceOwner(window, `${surface}/${raster.bodyKey}/0`);
      const address = (ref: typeof baselineRef) => `${WINDOW_RESOURCE.prefix}${owner}.${ref.hash}.${ref.bytes}`;
      const store = new UiDocumentStore("draw-raster");
      const requests: { key: string; page: number }[] = [];
      const setFormPage = (key: string, page: number) => requests.push({ key, page });
      let shown: { layersJson: string; rasterSourcesJson?: string } | undefined;
      let mounts = 0, unmounts = 0, revision = 0;
      const Host = ({ node: scene }: any) => {
        useEffect(() => {
          mounts++;
          return () => { unmounts++; };
        }, []);
        shown = scene.canvas2d;
        return null;
      };
      const retire = registerComponentSceneHostV1("canvas-2d", () => Host);
      const publish = (next: typeof detailRef, page?: { key: string; number: number; text: string }) => {
        const ids = { value: 3 };
        const layerBody = carrier(ids, layers.bodyKey, layerText);
        const rasterBody = next === baselineRef ? carrier(ids, raster.bodyKey, baseline) : (() => {
          const child = page
            ? scenePageCarrier(ids, `${page.key}.${page.number}`, page.text)
            : { rootId: 2, records: [container(2, `${address(next)}.1`, [])] };
          return { rootId: 1, records: [container(1, raster.bodyKey, [child.rootId]), ...child.records] };
        })();
        const bytes = scenePack({ cameraX: 0, cameraY: 0, zoom: 1, layersJson: "", lanes: [layerRef, next] });
        const mounted = node(0, surface, { type: "surface", kind: "canvas-2d", docSchema: canvas2dContract.schema, doc: { bytes }, bindings: [] }, [layerBody.rootId, rasterBody.rootId]);
        act(() => store.loadSnapshot({ surface: "draw-raster", revision: revision++, root: 0, nodes: [mounted, ...layerBody.records, ...rasterBody.records], layoutEpoch: 0n }));
      };
      try {
        surfaceSceneLaneCache.clear();
        publish(baselineRef);
        render(createElement(
          GuestDocumentWindowContext.Provider, { value: window },
          createElement(TreeWindowContext.Provider, { value: { bodyKey: raster.bodyKey, openStates: {}, setOpen: () => undefined, reportWindows: () => undefined, setFormPage } },
            createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: () => {} } })),
        ));
        expect(shown?.layersJson).toBe(layerText);
        expect(shown?.rasterSourcesJson).toBe(baseline);
        publish(detailRef);
        expect(requests).toContainEqual({ key: address(detailRef), page: 1 });
        expect(shown?.rasterSourcesJson).toBe(baseline);
        publish(detailRef, { key: address(baselineRef), number: 1, text: baseline });
        expect(shown?.rasterSourcesJson).toBe(baseline);
        publish(detailRef, { key: address(detailRef), number: 1, text: detail.slice(0, WINDOW_RESOURCE.pageBytes) });
        expect(requests).toContainEqual({ key: address(detailRef), page: 2 });
        expect(shown?.rasterSourcesJson).toBe(baseline);
        publish(detailRef, { key: address(detailRef), number: 2, text: detail.slice(WINDOW_RESOURCE.pageBytes) });
        expect(shown?.layersJson).toBe(layerText);
        expect(shown?.rasterSourcesJson).toBe(detail);
        expect([mounts, unmounts]).toEqual([1, 0]);
      } finally {
        cleanup();
        retire();
        surfaceSceneLaneCache.clear();
      }
    });

    it("admits only matching layer and source text for a raster scene", () => {
      const { spine, laneTexts } = canvas2dContract.roundTrip;
      const contents = Object.entries(laneTexts);
      for (const [key, text] of contents.filter(([key]) => key.endsWith(".layers") || key.endsWith(".rasterSources"))) {
        const superseded = text.replace("asset:seal", "asset:dead");
        expect(utf8ByteLength(superseded)).toBe(utf8ByteLength(text));
        for (const authored of [superseded, text.slice(0, -1), text]) {
          surfaceSceneLaneCache.clear();
          const { store, record } = surfaceWithLanes({ ...laneTexts, [key]: authored }, "canvas-2d", canvas2dContract.schema);
          const collected = canvas2dSurfaceLaneTexts(record, store.getState(), spine.lanes);
          expect(collected.get(key)).toBe(authored === text ? text : undefined);
        }
      }
    });

    it("restores every diagram layer from a payload larger than the surface doc", () => {
      const { layerJson, count, reference } = canvas2dContract.largeLayers;
      const payload = `[${Array<string>(count).fill(layerJson).join(",")}]`;
      expect(utf8ByteLength(payload)).toBe(reference.bytes);
      const lane = canvas2dContract.lanes.find((entry) => entry.lane === reference.lane)!;
      const spine = { cameraX: 0, cameraY: 0, zoom: 1, layersJson: "[]", lanes: [reference] };
      surfaceSceneLaneCache.clear();
      const { store, record } = surfaceWithLanes({ [lane.bodyKey]: payload }, "canvas-2d", canvas2dContract.schema);
      const collected = canvas2dSurfaceLaneTexts(record, store.getState(), spine.lanes);
      const scene = canvas2dSceneFromLanes(spine, collected);
      expect(scene.layersJson).toBe(payload);
      expect(JSON.parse(scene.layersJson)).toEqual(Array(count).fill(JSON.parse(layerJson)));
    });
  });

  describe("board-2d paged scene carrier", () => {

    it("publishes a complete directed board lane only after both authenticated pages arrive", () => {
      const windowId = "rewriting-before";
      const surfaceId = "trinity.rewriting.before";
      const lane = BOARD2D_SCENE_LANES.find((entry: { lane: string }) => entry.lane === "snapshot")!;
      const { spine } = board2dContract.roundTrip;
      const snapshot = {
        linkPolicy: "multigraph",
        nodes: [{ id: "a" }, { id: "b" }],
        edges: [{ id: "ab", source: "a", target: "b", label: "x".repeat(WINDOW_RESOURCE.pageBytes) }, { id: "ba", source: "b", target: "a" }, { id: "ab2", source: "a", target: "b" }],
      };
      const payload = JSON.stringify(snapshot);
      const ref = { lane: lane.lane, bytes: utf8ByteLength(payload), hash: windowResourceTextDigest([payload]) };
      const owner = windowResourceOwner(windowId, `${surfaceId}/${lane.bodyKey}/0`);
      const marker = `${WINDOW_RESOURCE.prefix}${owner}.${ref.hash}.${ref.bytes}.1`;
      const record = node(0, surfaceId, { type: "surface", kind: "board-2d", docSchema: board2dContract.schema, doc: { bytes: [] } }, [1]);
      const store = new UiDocumentStore(surfaceId);
      store.loadSnapshot({ surface: surfaceId, revision: 0, root: 0, nodes: [record, container(1, lane.bodyKey, [2]), container(2, marker, [])], layoutEpoch: 0n });
      expect(findSceneLaneResources(record as any, store.getState(), [ref], [lane], "other-window")).toEqual([]);
      const [plan] = findSceneLaneResources(record as any, store.getState(), [ref], [lane], windowId);
      expect(plan?.segments[0]?.page.resource.pages).toBe(2);

      const reader = new SceneLaneResourceReader(plan!);
      const first = reader.request!;
      const boundary = WINDOW_RESOURCE.pageBytes;
      expect(reader.accept({ resource: first.resource, index: 2 }, payload.slice(boundary))).toBe(false);
      expect(reader.accept(first, payload.slice(0, boundary))).toBe(true);
      expect(reader.text).toBeUndefined();
      expect(reader.accept(reader.request!, payload.slice(boundary))).toBe(true);

      const scene = board2dSceneFromLanes({ ...spine, lanes: [ref] }, new Map([[lane.bodyKey, reader.text!]]));
      expect(JSON.parse(scene.snapshotJson)).toEqual(snapshot);
    });
    it("restores a large Board selection from its matching carrier without replacing inline selections", () => {
      const { selectionCases, selectionInlineByteLimit, roundTrip } = board2dContract;
      const selection = BOARD2D_SCENE_LANES.find((entry: { lane: string }) => entry.lane === "selection")!;
      expect(selection?.field).toBe("selectionJson");
      for (const { stem, count, paged } of selectionCases) {
        const ids = Array.from({ length: count }, (_, index) => `${stem}:${index}`);
        const text = JSON.stringify(ids);
        const bytes = utf8ByteLength(text);
        expect(bytes > selectionInlineByteLimit).toBe(paged);
        if (!paged) {
          expect(board2dSceneFromLanes({ ...roundTrip.spine, selectionJson: text }, new Map()).selectionJson).toBe(text);
          continue;
        }
        expect(text.length).toBeLessThan(selectionInlineByteLimit);
        const ref = { lane: selection.lane, bytes, hash: windowResourceTextDigest([text]) };
        const spine = { ...roundTrip.spine, selectionJson: "[]", lanes: [ref] };
        const stale = JSON.stringify([...ids.slice(0, -1), ids.at(-1)!.replace(/.$/, "x")]);
        expect(utf8ByteLength(stale)).toBe(bytes);
        for (const payload of [stale, text]) {
          surfaceSceneLaneCache.clear();
          const { store, record } = surfaceWithLanes({ [selection.bodyKey]: payload }, "board-2d", board2dContract.schema);
          const collected = board2dSurfaceLaneTexts(record, store.getState(), spine.lanes);
          const restored = board2dSceneFromLanes(spine, collected);
          expect(restored.selectionJson).toBe(payload === text ? text : "[]");
        }
      }
    });

    it("keeps the accepted Board selection while its successor carrier is incomplete", () => {
      const fixture = board2dContract.selectionCases.find(entry => entry.paged)!;
      const selection = BOARD2D_SCENE_LANES.find((entry: { lane: string }) => entry.lane === "selection")!;
      const payload = JSON.stringify(Array.from({ length: fixture.count }, (_, index) => `${fixture.stem}:${index}`));
      const ref = { lane: selection.lane, bytes: utf8ByteLength(payload), hash: windowResourceTextDigest([payload]) };
      const baseline = '["previous"]';
      const surface = "before-selection-handoff";
      const store = new UiDocumentStore(surface);
      let shown: string | undefined;
      let revision = 0;
      const Host = ({ node: scene }: any) => { shown = scene.board2d?.selectionJson; return null; };
      const retire = registerComponentSceneHostV1("board-2d", () => Host);
      const publish = (next: boolean, text?: string, inline = baseline) => {
        const body = text === undefined ? undefined : carrier({ value: 1 }, selection.bodyKey, text);
        const { toolRunTrace: _trace, ...assembled } = board2dContract.roundTrip.assembled;
        const bytes = scenePack({ ...assembled, selectionJson: next ? "[]" : inline, lanes: next ? [ref] : [] });
        const mounted = node(0, surface, { type: "surface", kind: "board-2d", docSchema: board2dContract.schema, doc: { bytes }, bindings: [] }, body ? [body.rootId] : []);
        act(() => store.loadSnapshot({ surface, revision: revision++, root: 0, nodes: [mounted, ...(body?.records ?? [])], layoutEpoch: 0n }));
      };
      try {
        surfaceSceneLaneCache.clear();
        publish(false);
        render(createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: () => {} } }));
        expect(shown).toBe(baseline);
        publish(true);
        expect(shown).toBe(baseline);
        publish(true, payload.slice(0, -1));
        expect(shown).toBe(baseline);
        publish(true, payload);
        expect(shown === payload).toBe(true);
        publish(false, undefined, "[]");
        expect(shown).toBe("[]");
      } finally {
        cleanup();
        retire();
        surfaceSceneLaneCache.clear();
      }
    });

    it("mirrors the language-neutral board-2d lane declaration and walks the tool run trace lane back", () => {
      expect(BOARD2D_SCENE_LANES).toEqual(board2dContract.lanes);
      const { spine, laneTexts, assembled } = board2dContract.roundTrip;
      surfaceSceneLaneCache.clear();
      const { store, record } = surfaceWithLanes(laneTexts, "board-2d", board2dContract.schema);
      const collected = board2dSurfaceLaneTexts(record, store.getState(), spine.lanes);
      expect(Object.fromEntries(collected)).toEqual(laneTexts);
      expect(canvas2dSurfaceLaneTexts(record, store.getState(), spine.lanes).size).toBe(0);
      expect(board2dSceneFromLanes(spine, collected)).toEqual({ ...assembled, lanes: spine.lanes });
    });
  });

  describe("paint-2d paged scene carrier", () => {
    it("mirrors the language-neutral paint-2d lane declaration and walks the document-sync and assets lanes back", () => {
      expect(PAINT2D_SCENE_LANES).toEqual(paint2dContract.lanes);
      const { spine, laneTexts, assembled } = paint2dContract.roundTrip;
      surfaceSceneLaneCache.clear();
      const { store, record } = surfaceWithLanes(laneTexts, "paint-2d", paint2dContract.schema);
      const collected = paint2dSurfaceLaneTexts(record, store.getState(), spine.lanes);
      expect(Object.fromEntries(collected)).toEqual(laneTexts);
      expect(canvas2dSurfaceLaneTexts(record, store.getState(), spine.lanes).size).toBe(0);
      expect(paint2dSceneFromLanes(spine, collected)).toEqual({ ...assembled, lanes: spine.lanes });
    });
  });

  describe("node graph retained carriers", () => {
    it("restores oversized typed nodes and a Unicode host snapshot before host projection", async () => {
      const fixture = await loadGraphSceneLanesFixture();
      const nodes = Array.from({ length: fixture.nodeCount }, (_, index) => ({ ...fixture.node, id: String(index) }));
      const snapshot = JSON.stringify({ label: fixture.hostSnapshotLabel.repeat(fixture.repeatCount) });
      const laneTexts = { "framework.scene.nodeGraph.nodes": JSON.stringify(nodes), "framework.scene.nodeGraph.hostSnapshot": snapshot };
      const { store, record } = surfaceWithLanes(laneTexts, "node-graph", fixture.schema);
      const declared = Object.entries(laneTexts).map(([key, payload]) => ({ lane: NODE_GRAPH_SCENE_LANES.find((lane: AnyRecord) => lane.bodyKey === key)!.lane, bytes: utf8ByteLength(payload), hash: "fixture" }));
      const collected = nodeGraphSurfaceLaneTexts(record, store.getState(), declared);
      expect(Object.fromEntries(collected)).toEqual(laneTexts);
      expect(nodeGraphSceneFromLanes({ nodes: [], edges: [], lanes: declared }, collected)).toEqual({ nodes, edges: [], lanes: declared, hostSnapshotJson: snapshot });
      expect(utf8ByteLength(laneTexts["framework.scene.nodeGraph.nodes"])).toBeGreaterThan(32768);
    });
  });

  function scenePack(value: unknown): number[] {
    const varint = (count: number): number[] => (count < 0x80 ? [count] : [(count % 0x80) | 0x80, ...varint(Math.floor(count / 0x80))]);
    if (typeof value === "number") return [3, ...varint(value)];
    if (typeof value === "string") return [6, ...varint(utf8ByteLength(value)), ...new TextEncoder().encode(value)];
    if (Array.isArray(value)) return [10, ...varint(value.length), ...value.flatMap(scenePack)];
    const entries = Object.entries(value as AnyRecord);
    return [13, ...varint(entries.length), ...entries.flatMap(([key, item]) => [...scenePack(key), ...scenePack(item)])];
  }

  describe("scene cancellation owner", () => {
    it("resumes a stalled scene attempt without discarding accepted pages", () => {
      const { window, surface, bodyKey, ref, segments, firstPage } = resourceFixture;
      const lane = WORLD3D_SCENE_LANES.find((entry: any) => entry.bodyKey === bodyKey)!;
      const record = node(0, surface, { type: "surface", kind: "world-3d", docSchema: contract.schema, doc: { bytes: [] }, bindings: [] }, [1]);
      const store = new UiDocumentStore("s");
      const asked = new Map<string, number>();
      const keys = segments.map(segment => `framework.resource.v1.${segment.owner}.${segment.digest}.${segment.bytes}`);
      const firstText = firstPage.scalar.repeat(firstPage.repeat);
      let attempt = "";
      let revision = 0;
      const publish = (page?: { segment: number; index: number; attempt?: string }) => {
        const ids = { value: 2 };
        const records = [record];
        const children = keys.map((base, index) => {
          if (page?.segment === index) {
            const key = base + (page.attempt === "original" ? "" : attempt) + "." + page.index;
            const text = index === 0 && page.index === 1 ? firstText : segments[index]!.pages[page.index - 1]!;
            const built = scenePageCarrier(ids, key, text);
            records.push(...built.records);
            return built.rootId;
          }
          const id = ids.value++;
          records.push(container(id, base + attempt + ".1", []));
          return id;
        });
        store.loadSnapshot({ surface: "s", revision: revision++, root: 0, nodes: [...records, container(1, bodyKey, children)], layoutEpoch: 0n });
      };
      const wrapper = ({ children }: { children: ReactNode }) => createElement(GuestDocumentWindowContext.Provider, { value: window }, createElement(TreeWindowContext.Provider, { value: { bodyKey, openStates: {}, setOpen: () => undefined, reportWindows: () => undefined, setFormPage: (key: string, page: number) => page ? asked.set(key, page) : asked.delete(key) } }, children));
      vitest.vi.useFakeTimers();
      publish();
      const hook = renderHook(() => useSceneResourceTexts(record as any, store, [ref], [lane]), { wrapper });
      let oldRetry: (() => void) | undefined;
      let at = 0;
      try {
        for (const step of stalledAttempt) {
          act(() => vitest.vi.advanceTimersByTime(step.at - at));
          at = step.at;
          if ("page" in step && step.page) {
            act(() => publish(step.page));
            hook.rerender();
          }
          if ("retry" in step) {
            oldRetry = hook.result.current.retry;
            act(oldRetry);
            const first = [...asked.keys()][0]!;
            attempt = first.slice(keys[0]!.length);
            expect(attempt).toMatch(/^\.g[1-9][0-9]*$/u);
          }
          if ("staleRetry" in step && oldRetry) act(oldRetry);
          expect(hook.result.current.stalled, `at ${at}`).toBe(step.stalled);
          expect(hook.result.current.canRetry).toBe(step.stalled);
          expect(hook.result.current.failed).toBe(false);
          expect(hook.result.current.progress?.received ?? null).toBe(step.received);
          expect([...asked].sort()).toEqual(step.waiting.map(([segment, page]) => [keys[segment!] + attempt, page]).sort());
        }
        expect(hook.result.current.texts.get(bodyKey)).toBe(firstText + "ä🧱x");
      } finally {
        hook.unmount();
        vitest.vi.useRealTimers();
      }
    });

    it("does not cancel the replacement store with a stale callback", () => {
      const { window, surface, bodyKey, ref, segments } = resourceFixture;
      const lane = WORLD3D_SCENE_LANES.find((entry: any) => entry.bodyKey === bodyKey)!;
      const record = node(0, surface, { type: "surface", kind: "world-3d", docSchema: contract.schema, doc: { bytes: [] }, bindings: [] }, [1]);
      const markers = segments.map((segment, index) => container(index + 2, `framework.resource.v1.${segment.owner}.${segment.digest}.${segment.bytes}.1`, []));
      const makeStore = () => {
        const store = new UiDocumentStore("s");
        store.loadSnapshot({ surface: "s", revision: 0, root: 0, nodes: [record, container(1, bodyKey, markers.map(marker => marker.id)), ...markers], layoutEpoch: 0n });
        return store;
      };
      const asked = new Map<string, number>();
      const wrapper = ({ children }: { children: ReactNode }) => createElement(GuestDocumentWindowContext.Provider, { value: window }, createElement(TreeWindowContext.Provider, { value: { bodyKey, openStates: {}, setOpen: () => undefined, reportWindows: () => undefined, setFormPage: (key: string, page: number) => page ? asked.set(key, page) : asked.delete(key) } }, children));
      const first = makeStore();
      const second = makeStore();
      const hook = renderHook(({ store }) => useSceneResourceTexts(record as any, store, [ref], [lane]), { wrapper, initialProps: { store: first } });
      const staleCancel = hook.result.current.cancel;
      expect(asked.size).toBe(2);
      hook.rerender({ store: second });
      expect(asked.size).toBe(2);
      act(() => staleCancel());
      expect(asked.size).toBe(2);
      expect(hook.result.current.cancelledBodyKeys.size).toBe(0);
      act(() => hook.result.current.cancel());
      expect(asked.size).toBe(0);
      act(() => hook.result.current.restart());
      expect([...asked.keys()].every(key => /\.g[1-9][0-9]*$/.test(key))).toBe(true);
      expect(asked.size).toBe(2);
      hook.unmount();
      expect(asked.size).toBe(0);
    });
  });

  describe("sealed page arrival", () => {
    it.each(sealedPages.cases)("$name", (entry) => {
      const records = new Map<number, AnyRecord>(entry.leaves.map(leaf => [leaf.id, textLeaf(leaf.id, leaf.key, leaf.text)]));
      const root = container(0, "page", entry.children);
      const result = inspectScenePage({ nodes: records } as any, root as UiNodeRecord);
      expect(result.text).toBe(entry.text);
      expect(result.sealed).toBe(entry.sealed);
    });
  });

  describe("paged surface replacement", () => {
    let locale: ReturnType<typeof createShellI18nInstance>;
    vitest.beforeEach(() => { locale = createShellI18nInstance("en"); });
    vitest.afterEach(() => { cleanup(); disposeShellI18nInstance(locale); vitest.vi.useRealTimers(); });
    const lane = WORLD3D_SCENE_LANES.find((entry: any) => entry.bodyKey === resourceFixture.bodyKey)!;
    const paged = resourceFixture.firstPage.scalar.repeat(resourceFixture.firstPage.repeat) + "ä🧱x";
    const texts: Record<string, string> = { first: "[1]", second: "[2,2]", paged };
    const ref = (scene: string) => (scene === "paged" ? resourceFixture.ref : { lane: lane.lane, bytes: utf8ByteLength(texts[scene]!), hash: windowResourceTextDigest([texts[scene]!]) });

    it.each(heldCases)("$name", async ({ steps }) => {
      if (steps.some(step => step.advanceMilliseconds !== undefined)) vitest.vi.useFakeTimers();
      let mounts = 0;
      let unmounts = 0;
      let shown: string | null = null;
      const Host = ({ node: scene }: any) => {
        useEffect(() => {
          mounts += 1;
          return () => { unmounts += 1; };
        }, []);
        shown = scene.world3d.meshesJson;
        return null;
      };
      const retire = registerComponentSceneHostV1("world-3d", () => Host);
      surfaceSceneLaneCache.clear();
      const store = new UiDocumentStore("s");
      const requests: number[] = [];
      const activeRequests = new Map<string, number>();
      let retryGeneration = 0;
      let previousGeneration = 0;
      const setFormPage = (key: string, page: number) => {
        requests.push(page);
        if (page) activeRequests.set(key, page); else activeRequests.delete(key);
        const generation = /\.g([1-9][0-9]*)$/.exec(key);
        if (page && generation && retryGeneration !== Number(generation[1])) { previousGeneration = retryGeneration; retryGeneration = Number(generation[1]); }
      };
      const snapshot = (step: any, revision: number) => {
        const nextId = { value: 2 };
        const records: AnyRecord[] = [];
        let children: number[];
        if (step.publish === "inline") {
          const built = carrier(nextId, lane.bodyKey, texts[step.scene]!);
          records.push(...built.records);
          children = [built.rootId];
        } else {
          const markers = resourceFixture.segments.map((segment, index) => {
            const key = `framework.resource.v1.${segment.owner}.${segment.digest}.${segment.bytes}`;
            if (step.publish !== "page" || step.segment !== index) {
              const id = nextId.value++;
              records.push(container(id, `${key}.1`, []));
              return id;
            }
            const text = index === 0 && step.page === 1 ? resourceFixture.firstPage.scalar.repeat(resourceFixture.firstPage.repeat) : segment.pages[step.page - 1]!;
            const attempt = step.old ? `${key}.g${previousGeneration}` : step.fresh ? `${key}.g${retryGeneration}` : key;
            const built = carrier(nextId, `${attempt}.${step.page}`, step.almost ? text.slice(0, -1) : step.short ? "x" : step.corrupt ? text.replace("ä", "ö") : text);
            const leaves = built.records.filter(record => record.component.type === "text");
            if (!step.almost) leaves.at(-1)!.key = `framework.resource.complete.${leaves.length}`;
            if (step.missing && leaves.length < 2) throw new Error("The partial page fixture needs multiple leaves");
            records.push(...built.records.filter(record => !step.missing || record.id !== leaves[0]!.id));
            return built.rootId;
          });
          records.push(container(1, lane.bodyKey, markers));
          children = [1];
        }
        const declared = ref(step.scene);
        const bytes = scenePack({ cameraJson: "{}", meshesJson: "", instancesJson: "", selectionJson: "", lanes: [declared] });
        const surface = node(0, resourceFixture.surface, { type: "surface", kind: "world-3d", docSchema: contract.schema, doc: { bytes }, bindings: [] }, children);
        store.loadSnapshot({ surface: "s", revision, root: 0, nodes: [surface, ...records], layoutEpoch: 0n });
      };
      const tree = () => createElement(UiI18nProvider, { instance: locale }, createElement(
        GuestDocumentWindowContext.Provider,
        { value: resourceFixture.window },
        createElement(TreeWindowContext.Provider, { value: { bodyKey: lane.bodyKey, openStates: {}, setOpen: () => undefined, reportWindows: () => undefined, setFormPage } }, createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: () => {} } })),
      ));
      let view: ReturnType<typeof render> | undefined;
      let seen = false;
      for (const [revision, step] of steps.entries()) {
        if (step.advanceMilliseconds !== undefined) {
          act(() => vitest.vi.advanceTimersByTime(step.advanceMilliseconds!));
        } else if (step.cancel) {
          act(() => (view!.container.querySelector("[data-scene-transfer-cancel]") as HTMLButtonElement).click());
          expect(activeRequests.size).toBe(0);
        } else if (step.restart) {
          act(() => (view!.container.querySelector("[data-scene-transfer-restart]") as HTMLButtonElement).click());
          expect(retryGeneration).toBeGreaterThan(0);
        } else if (step.retry) {
          act(() => { const button = view!.container.querySelector("[data-scene-transfer-retry]") as HTMLButtonElement; button.click(); button.click(); });
          expect(retryGeneration).toBeGreaterThan(0);
        } else act(() => snapshot(step, revision));
        view ??= render(tree());
        expect(Boolean(view.container.querySelector("[data-scene-transfer-cancelled]")), `step ${revision}`).toBe(Boolean(step.cancelled));
        if (step.cancelled) {
          expect(activeRequests.size).toBe(0);
          const box = view.container.querySelector("[data-scene-transfer-cancelled]")!;
          const previous = locale.language ?? "en";
          await act(async () => { await locale.changeLanguage("en"); });
          expect(box.querySelector("[role=status]")?.textContent).toBe("Surface loading cancelled.");
          expect(box.querySelector("button")?.textContent).toBe("Restart loading");
          await act(async () => { await locale.changeLanguage("de"); });
          expect(box.querySelector("[role=status]")?.textContent).toBe("Laden der Oberfläche abgebrochen.");
          expect(box.querySelector("button")?.textContent).toBe("Laden neu starten");
          await act(async () => { await locale.changeLanguage(previous); });
        }
        if (step.almost) {
          const segment = resourceFixture.segments[0]!;
          expect(activeRequests.get(`framework.resource.v1.${segment.owner}.${segment.digest}.${segment.bytes}`)).toBe(1);
        }
        const expected = step.shows === null ? null : texts[step.shows]!;
        seen ||= expected !== null;
        expect(shown, `step ${revision}`).toBe(expected);
        expect(view.container.querySelector("progress") !== null, `step ${revision}`).toBe(step.busy);
        expect(Boolean(view.container.querySelector("[role=alert]")), `step ${revision}`).toBe(Boolean(step.failed));
        if (step.failed) {
          const alert = view.container.querySelector("[role=alert]")!;
          expect(alert.textContent).toBeTruthy();
          expect(alert.parentElement?.classList.contains("bg-background")).toBe(true);
          expect(alert.parentElement?.classList.contains("text-foreground")).toBe(true);
          const previous = locale.language ?? "en";
          await act(async () => { await locale.changeLanguage("en"); });
          expect(alert.textContent).toBe("Could not load surface.");
          expect(alert.parentElement?.querySelector("button")?.textContent).toBe("Retry");
          await act(async () => { await locale.changeLanguage("de"); });
          expect(alert.textContent).toBe("Oberfläche konnte nicht geladen werden.");
          expect(alert.parentElement?.querySelector("button")?.textContent).toBe("Erneut versuchen");
          await act(async () => { await locale.changeLanguage(previous); });
        }
        const actions = [...view.container.querySelectorAll("[data-scene-transfer-retry], [data-scene-transfer-cancel], [data-scene-transfer-restart]")];
        for (const action of actions) {
          expect(action.hasAttribute("data-shared-border-cell")).toBe(true);
          expect(action.parentElement?.hasAttribute("data-shared-border-cells")).toBe(true);
          expect(action.parentElement?.getAttribute("data-shared-border-edges")).toBe("top");
        }
        if (step.busy) {
          const progress = view.container.querySelector("progress")!;
          const status = view.container.querySelector("[role=status]");
          expect(progress.getAttribute("aria-label")).toBeTruthy();
          if (step.stalled) {
            expect(status?.textContent).toBeTruthy();
            expect(status?.textContent).not.toBe(progress.getAttribute("aria-label"));
            expect(view.container.querySelector("[data-scene-transfer-retry]")).not.toBeNull();
          } else expect(status?.textContent).toBe(progress.getAttribute("aria-label"));
          if (step.received !== undefined) expect(Number(progress.getAttribute("value"))).toBe(step.received);
        }
        expect([mounts, unmounts], `step ${revision}`).toEqual([seen ? 1 : 0, 0]);
      }
      if (!steps.at(-1)!.busy) {
        expect(requests.at(-1) ?? 0).toBe(0);
        expect(activeRequests.size).toBe(0);
      }
      cleanup();
      expect(activeRequests.size).toBe(0);
      retire();
    });
  });

  describe("content-addressed scene meshes", () => {
    const meshes = WORLD3D_SCENE_LANES.find((entry: any) => entry.lane === "meshes")!;
    const contents = contentFixture.contents as Record<string, string>;
    const keys = contentFixture.keys as Record<string, string>;
    const owner = windowResourceOwner(contentFixture.window, `${contentFixture.surface}/${WINDOW_RESOURCE.contentBodyKey}`);
    const resourceKey = (name: string) => `${WINDOW_RESOURCE.prefix}${owner}.${keys[name]}`;
    const nameOf = (key: string) => Object.keys(keys).find((name) => resourceKey(name) === key)!;
    const laneText = (names: readonly string[]) => JSON.stringify(names.map((name) => ({ id: name, content: keys[name] })));
    const frame = (key: string, text: string, page = 1) => `${key}.${page} ${utf8ByteLength(text)}\n${text}`;

    it("derives the owner and content keys an independent implementation derives", () => {
      expect(owner).toBe(contentFixture.owner);
      for (const [name, text] of Object.entries(contents)) {
        let hash = 0xcbf29ce484222325n;
        for (const byte of new TextEncoder().encode(text)) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n);
        expect(keys[name]).toBe(`${hash.toString(16).padStart(16, "0")}.${Buffer.byteLength(text, "utf8")}`);
      }
    });

    it.each(contentFixture.cases)("$name", ({ steps }) => {
      let mounts = 0;
      let unmounts = 0;
      let shown: any;
      const Host = ({ node: scene }: any) => {
        useEffect(() => {
          mounts += 1;
          return () => { unmounts += 1; };
        }, []);
        shown = scene.world3d;
        return null;
      };
      const retire = registerComponentSceneHostV1("world-3d", () => Host);
      surfaceSceneLaneCache.clear();
      const store = new UiDocumentStore("s");
      const asked = new Map<string, number>();
      const setFormPage = (key: string, page: number) => (page === 0 ? asked.delete(key) : asked.set(key, page));
      let scene: readonly string[] = [];
      let revision = 0;
      const publish = (frames: string) => {
        const nextId = { value: 1 };
        const lane = carrier(nextId, meshes.bodyKey, laneText(scene));
        const content = carrier(nextId, WINDOW_RESOURCE.contentBodyKey, frames);
        const text = laneText(scene);
        const declared = { lane: meshes.lane, bytes: utf8ByteLength(text), hash: windowResourceTextDigest([text]) };
        const bytes = scenePack({ cameraJson: "{}", meshesJson: "", instancesJson: "", selectionJson: "", lanes: [declared] });
        const surface = node(0, contentFixture.surface, { type: "surface", kind: "world-3d", docSchema: contract.schema, doc: { bytes }, bindings: [] }, frames ? [lane.rootId, content.rootId] : [lane.rootId]);
        act(() => store.loadSnapshot({ surface: "s", revision: revision++, root: 0, nodes: [surface, ...lane.records, ...(frames ? content.records : [])], layoutEpoch: 0n }));
      };
      const tree = () => createElement(
        GuestDocumentWindowContext.Provider,
        { value: contentFixture.window },
        createElement(TreeWindowContext.Provider, { value: { bodyKey: meshes.bodyKey, openStates: {}, setOpen: () => undefined, reportWindows: () => undefined, setFormPage } }, createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: () => {} } })),
      );
      let view: ReturnType<typeof render> | undefined;
      let seen = false;
      steps.forEach((step: any, index: number) => {
        if (step.scene) scene = step.scene;
        const frames = [
          ...(step.gone ?? []).map((name: string) => `${resourceKey(name)} gone\n`),
          ...(step.answer ?? []).map((name: string) => frame(resourceKey(name), contents[name]!)),
        ].join("");
        publish(frames);
        view ??= render(tree());
        const label = `step ${index}`;
        expect([...asked.keys()].map(nameOf).sort(), label).toEqual([...step.requests].sort());
        seen ||= step.shows !== null;
        if (step.shows === null) expect(shown, label).toBeUndefined();
        else {
          expect(shown.meshesJson, label).toBe(laneText(step.shows));
          expect([...shown.meshContent.keys()].sort(), label).toEqual(step.shows.map((name: string) => keys[name]).sort());
          for (const name of step.shows) expect(shown.meshContent.get(keys[name]!)).toEqual(JSON.parse(contents[name]!));
        }
        expect(view.container.querySelector("progress") !== null, label).toBe(!step.idle && step.requests.length > 0);
        expect([mounts, unmounts], label).toEqual([seen ? 1 : 0, 0]);
      });
      cleanup();
      expect(asked.size).toBe(0);
      retire();
    });

    /** ⚖️ LAW: a producer that keeps room for the run's trace brings a content page by page; the host element asks for
     * the next page after each publication, keeps the trace lane whole and draws the mesh once the last page is in. */
    it("assembles the pages of a content beside a full trace lane and draws the mesh", () => {
      const trace = WORLD3D_SCENE_LANES.find((entry: any) => entry.lane === "toolRunTrace")!;
      const traceText = "A".repeat(Math.ceil(262_144 / 3) * 4);
      const mesh = JSON.stringify({ positions: Array.from({ length: (WINDOW_RESOURCE.pageBytes * 3) / 4 }, (_, index) => index % 9), indices: [0, 1, 2] });
      expect(mesh.length).toBeGreaterThan(WINDOW_RESOURCE.pageBytes);
      const key = `${windowResourceTextDigest([mesh])}.${mesh.length}`;
      const address = `${WINDOW_RESOURCE.prefix}${owner}.${key}`;
      let shown: any;
      const retire = registerComponentSceneHostV1("world-3d", () => ({ node: scene }: any) => {
        shown = scene.world3d;
        return null;
      });
      surfaceSceneLaneCache.clear();
      const store = new UiDocumentStore("s");
      const asked = new Map<string, number>();
      const setFormPage = (resource: string, page: number) => (page === 0 ? asked.delete(resource) : asked.set(resource, page));
      let revision = 0;
      const publish = (frames: string, traceValue = traceText) => {
        const nextId = { value: 1 };
        const texts = [laneText([]).replace("[]", JSON.stringify([{ id: "result", content: key }])), traceValue];
        const lanes = [meshes, trace].map((entry: any, index) => carrier(nextId, entry.bodyKey, texts[index]!));
        const content = carrier(nextId, WINDOW_RESOURCE.contentBodyKey, frames);
        const declared = [meshes, trace].map((entry: any, index) => ({ lane: entry.lane, bytes: utf8ByteLength(texts[index]!), hash: windowResourceTextDigest([texts[index]!]) }));
        const bytes = scenePack({ cameraJson: "{}", meshesJson: "", instancesJson: "", selectionJson: "", lanes: declared });
        const carriers = [...lanes, ...(frames ? [content] : [])];
        const surface = node(0, contentFixture.surface, { type: "surface", kind: "world-3d", docSchema: contract.schema, doc: { bytes }, bindings: [] }, carriers.map((entry) => entry.rootId));
        act(() => store.loadSnapshot({ surface: "s", revision: revision++, root: 0, nodes: [surface, ...carriers.flatMap((entry) => entry.records)], layoutEpoch: 0n }));
      };
      publish("");
      const view = render(createElement(
        GuestDocumentWindowContext.Provider,
        { value: contentFixture.window },
        createElement(TreeWindowContext.Provider, { value: { bodyKey: meshes.bodyKey, openStates: {}, setOpen: () => undefined, reportWindows: () => undefined, setFormPage } }, createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: () => {} } })),
      ));
      expect([...asked]).toEqual([[address, 1]]);
      publish(frame(address, mesh.slice(0, WINDOW_RESOURCE.pageBytes)));
      expect([...asked]).toEqual([[address, 2]]);
      expect(view.container.querySelector("progress")).not.toBeNull();
      publish(frame(address, mesh.slice(WINDOW_RESOURCE.pageBytes), 2));
      expect(shown.meshContent.get(key)).toEqual(JSON.parse(mesh));
      expect(shown.toolRunTraceJson ?? shown.toolRunTrace).toBe(traceText);
      const renderedContents = shown.meshContent;
      const updatedTrace = "B" + traceText.slice(1);
      publish("", updatedTrace);
      expect(shown.toolRunTraceJson ?? shown.toolRunTrace).toBe(updatedTrace);
      expect(shown.meshContent).toBe(renderedContents);
      expect(view.container.querySelector("progress")).toBeNull();
      cleanup();
      expect(asked.size).toBe(0);
      retire();
    });

    it("reads a content of several pages and several resources page by page", () => {
      const first = `[${"1,".repeat(WINDOW_RESOURCE.pageBytes / 2)}`;
      const second = "2]";
      const parts = [first, second].map((text) => ({ text, key: `${windowResourceTextDigest([text])}.${text.length}` }));
      const reference = parts.map((part) => part.key).join("+");
      const content = new SceneContentStore(contentFixture.window, contentFixture.surface);
      content.want([reference]);
      const address = (index: number) => `${WINDOW_RESOURCE.prefix}${owner}.${parts[index]!.key}`;
      expect(content.batch()).toEqual([{ key: address(0), page: 1 }, { key: address(1), page: 1 }]);
      content.accept(frame(address(0), first.slice(0, WINDOW_RESOURCE.pageBytes)) + frame(address(1), second));
      expect(content.batch()).toEqual([{ key: address(0), page: 2 }]);
      expect(content.progress()).toEqual({ received: WINDOW_RESOURCE.pageBytes + second.length, total: first.length + second.length });
      content.accept(frame(address(0), first.slice(WINDOW_RESOURCE.pageBytes), 2));
      expect(content.holds([reference])).toBe(true);
      expect((content.contents.get(reference) as number[]).at(-1)).toBe(2);
      content.want([]);
      content.retain([]);
      expect(content.contents.size).toBe(0);
    });

    it("leaves a truncated frame out and reads the whole one before it", () => {
      expect(sceneContentFrames("a.1 2\näb.1 9\nxy")).toEqual([{ key: "a.1", text: "ä" }]);
    });

    it("keeps the geometry of an unchanged mesh and disposes the geometry of an unreferenced one", async () => {
      const { useWorldMeshVisuals } = await import("../../../🌐️World3dHost/🧱️instance-layers/🟦️.tsx");
      const { advanceWorldMeshResidency } = await import("../../../🌐️World3dHost/🎨️mesh-render/🧱️mesh-parsing-and-residency/🟦️.ts");
      const data = new Map(Object.entries(contents).map(([name, text]) => [keys[name]!, JSON.parse(text)]));
      const first = advanceWorldMeshResidency(null, laneText(["wallA", "wallB"]), data);
      const second = advanceWorldMeshResidency(first, laneText(["wallA", "wallC"]), data);
      expect(second.records[0]).toBe(first.records[0]);
      const hook = renderHook(({ records, revision }) => useWorldMeshVisuals(records, revision), { initialProps: { records: first.records, revision: 1 } });
      const kept = hook.result.current.get("wallA")!;
      const dropped = hook.result.current.get("wallB")!;
      let disposed = 0;
      let keptDisposed = 0;
      dropped.geometry!.addEventListener("dispose", () => { disposed += 1; });
      kept.geometry!.addEventListener("dispose", () => { keptDisposed += 1; });
      hook.rerender({ records: second.records, revision: 2 });
      expect(hook.result.current.get("wallA")).toBe(kept);
      expect([disposed, keptDisposed]).toEqual([1, 0]);
      hook.unmount();
      expect(keptDisposed).toBe(1);
    });
  });

  describe("paged surface routing", () => {
    /** ⚖️ LAW: the Interpreter routes a surface through `PagedSurfaceView` iff that kind publishes
     * lanes. `SurfaceView` used to repeat the kind list by hand and `paint-2d` was missing from it
     * while `Paint2dScene::split_lanes` split `documentSyncJson`/`assetsJson` unconditionally, so
     * `Paint2dHost` received `""` for both fields and swallowed it in its own `try/catch`: the raster
     * pane's composite and navigator rendered completely empty, with no console error and no texture
     * upload (measured on :6033, ticket 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP). The routing
     * decision is now the lane table's own membership, and this law pins that table against every lane
     * declaration the scene module publishes. */
    it("gives every lane-publishing scene kind a lane table, and none to a kind without lanes", () => {
      expect(surfaceKindSceneLanes("world-3d")).toEqual(WORLD3D_SCENE_LANES);
      expect(surfaceKindSceneLanes("canvas-2d")).toEqual(CANVAS2D_SCENE_LANES);
      expect(surfaceKindSceneLanes("board-2d")).toEqual(BOARD2D_SCENE_LANES);
      expect(surfaceKindSceneLanes("paint-2d")).toEqual(PAINT2D_SCENE_LANES);
      expect(surfaceKindSceneLanes("tiled-map")?.length).toBeGreaterThan(0);
      expect(surfaceKindSceneLanes("table")).toEqual(tableContract.lanes);
      expect(surfaceKindSceneLanes("text-editor")).toEqual([{ lane: "buffer", field: textEditorContract.field, bodyKey: textEditorContract.laneKey, optional: false }]);
      expect(surfaceKindSceneLanes("node-graph")).toEqual(NODE_GRAPH_SCENE_LANES);
      expect(surfaceKindSceneLanes("icon-render")?.map((lane: AnyRecord) => lane.lane)).toEqual(["request"]);
      for (const kind of ["ink-canvas", "diff-view", "event-feed"]) {
        expect(surfaceKindSceneLanes(kind)).toBeUndefined();
      }
    });
  });
}
