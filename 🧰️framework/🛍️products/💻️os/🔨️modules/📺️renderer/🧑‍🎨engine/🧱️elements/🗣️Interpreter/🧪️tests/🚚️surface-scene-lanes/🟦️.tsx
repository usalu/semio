import { surfaceKindSceneFromLanes } from "../../🔌️surface-bridge/🟦️.tsx";
import { loadWorld3dSceneLanesFixture, loadCanvas2dSceneLanesFixture, loadBoard2dSceneLanesFixture, loadPaint2dSceneLanesFixture, loadSceneTableLanesFixture, loadTextEditorLanesFixture, loadGraphSceneLanesFixture } from "@semio-tech/ui/testing/fixtures";
import { findSceneLaneResources, SceneLaneResourceReader } from "../../🚚️surface-scene-lanes/📥️resources/🟦️.ts";
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { useSceneResourceTexts } from "../../🚚️surface-scene-lanes/⚛️receive/🟦️.ts";
import { GuestDocumentWindowContext, LocalDocumentWindowContext } from "../../🧭️local-document-owner/🟦️.ts";
import { TreeWindowContext } from "../../🪟️tree-windows/🟦️.ts";
import { act, renderHook } from "@testing-library/react";
import { createElement, type ReactNode } from "../../../⚛️react-port/🟦️.ts";
import resourceFixture from "./🔣️resources.json" with { type: "json" };
type TestSource = { readonly url: string };

/** 🚚️ The React half of the world-3d paged scene carrier's laws, read from the SAME language-neutral
 * declaration the Rust producer is pinned against
 * (`🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🚚️world3d-scene-lanes/🔣️.json`). */
export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: any, source: TestSource): Promise<void> {
  const { nodeGraphSurfaceLaneTexts, nodeGraphSceneFromLanes, UiDocumentStore, surfaceSceneLaneCache, utf8ByteLength, world3dSurfaceLaneTexts, canvas2dSurfaceLaneTexts, board2dSurfaceLaneTexts, paint2dSurfaceLaneTexts, world3dSceneFromLanes, canvas2dSceneFromLanes, board2dSceneFromLanes, paint2dSceneFromLanes, WORLD3D_SCENE_LANES, NODE_GRAPH_SCENE_LANES, CANVAS2D_SCENE_LANES, BOARD2D_SCENE_LANES, PAINT2D_SCENE_LANES, WORLD3D_SCENE_LANE_KEY_PREFIX, world3dSceneLaneForBodyKey, surfaceKindSceneLanes } = dependencies;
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
        expect(reader.accept(plan!.segments[1]!.page, segments[1]!.pages[0]!)).toBe(false);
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

    it("requests one scene resource at a time and clears the request on transfer or unmount", () => {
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
          const built = carrier(nextId, `${resourceKey(segment)}.${page}`, text);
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
      expect(requests).toEqual([[first, 2]]);
      act(() => publish(1, 0, 2, segments[0]!.pages[1]!));
      hook.rerender();
      expect(requests).toEqual([[first, 2], [first, 0], [second, 1]]);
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
      expect(hook.result.current.texts.size).toBe(0);
      expect(requests.at(-1)).toEqual([first, 2]);
      act(() => store.loadSnapshot({ surface: "s", revision: 8, root: 0, nodes: [record, container(1, bodyKey, [])], layoutEpoch: 0n }));
      hook.rerender();
      expect(requests.at(-1)).toEqual([first, 2]);
      const corruptInline = carrier({ value: 1 }, bodyKey, firstText + "ä🧱y");
      record.children = [corruptInline.rootId];
      act(() => store.loadSnapshot({ surface: "s", revision: 9, root: 0, nodes: [record, ...corruptInline.records], layoutEpoch: 0n }));
      hook.rerender();
      expect(requests.at(-1)).toEqual([first, 2]);
      record.children = [inline.rootId];
      act(() => store.loadSnapshot({ surface: "s", revision: 10, root: 0, nodes: [record, ...inline.records], layoutEpoch: 0n }));
      hook.rerender();
      expect(requests.slice(-2)).toEqual([[first, 2], [first, 0]]);
      expect(hook.result.current.progress).toBeUndefined();
      hook.unmount();
      record.children = [1];
      publish(3, 0, 1, firstText);
      const cancelled = renderHook(() => useSceneResourceTexts(record as any, store, [ref], [lane]), { wrapper });
      cancelled.unmount();
      expect(requests.slice(-2)).toEqual([[first, 2], [first, 0]]);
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

      const body = built("puzzle3d-main-perspective", { type: "surface", kind: "world-3d", docSchema: contract.schema, doc: { bytes: [] }, bindings: [] }, Object.entries(laneTexts).map(([key, payload]) => builtCarrier(key, payload)));
      const store = new UiDocumentStore("window:puzzle3d-main-perspective");
      store.loadSnapshot(builtNodeToSnapshot("window:puzzle3d-main-perspective", body as any));
      const state = store.getState();
      const record = state.nodes.get(state.root!)!;
      expect(record.component.type).toBe("surface");

      const declared = Object.entries(laneTexts).map(([key, payload]) => ({ lane: world3dSceneLaneForBodyKey(key)!.lane, bytes: utf8ByteLength(payload), hash: `nakagin-${key.slice(-4)}` }));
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
      for (const kind of [ "icon-render", "ink-canvas", "diff-view", "event-feed"]) {
        expect(surfaceKindSceneLanes(kind)).toBeUndefined();
      }
    });
  });
}
