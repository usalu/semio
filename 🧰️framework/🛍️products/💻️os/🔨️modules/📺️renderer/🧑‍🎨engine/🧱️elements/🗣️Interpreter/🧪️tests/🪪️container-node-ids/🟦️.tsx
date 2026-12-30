import activation from "./activation.json" with { type: "json" };
import { disclosures, loadCompositeInputFixtures, loadUiSurfaceLifetimeFixture, loadSurfaceHostRetentionFixture } from "@semio-tech/ui/testing/fixtures";
type TestSource = { readonly url: string };

/** 🪪️ Every interpreted container carries its authored stable DOM id — including the two wrapper roles
 * (`section`/`group` and `field`) that used to render one without it, so an app's own authored section
 * and field rows were unreachable by id while the control inside them was not (ticket
 * 26/09/02/PUZZLE-3D-END-TO-END wave B12: puzzle 3d's whole Settings panel is authored exactly that
 * way — `ui::section(...).try_id("puzzle3d-play-settings")` over four
 * `ui::field(...).try_id("puzzle3d-play-settings.grid-spacing")` rows). */
export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: any, source: TestSource): Promise<void> {
  const { UiDocumentStore, UiNodeView } = dependencies;
  const { describe, expect, it, afterEach } = vitest;
  void source;

  const { cleanup, fireEvent, render } = await import("@semio-tech/ui-react/test");
  const { createElement } = await import("react");
  const lifetime = await loadUiSurfaceLifetimeFixture();

  type AnyRecord = Record<string, any>;

  const TEST_STYLE = { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" };
  const TEST_ACCESSIBILITY = { label: null, description: null, live: "off", shortcut: null, hidden: false };
  const SURFACE = "panel:settings";

  function node(id: number, key: string, component: AnyRecord, children: readonly number[] = []): AnyRecord {
    return { id, key, component, layout: { kind: "leaf", width: "hug", height: "hug" }, style: TEST_STYLE, activity: "idle", disabled: false, transition: null, accessibility: TEST_ACCESSIBILITY, bindings: [], menu: null, children: [...children] };
  }

  function container(id: number, key: string, role: string, label: string | null, children: readonly number[]): AnyRecord {
    return node(id, key, { type: "container", role, label, description: null, required: null, error: null, defaultOpen: null, dropOverlay: null }, children);
  }

  function mount(nodes: readonly AnyRecord[], root: number) {
    const store = new UiDocumentStore(SURFACE);
    store.loadSnapshot({ surface: SURFACE, revision: 1, root, nodes: [...nodes] });
    return render(createElement(UiNodeView, { store, id: root, context: { store, onAction: () => {}, onIntent: () => {} } }));
  }

  function stepper(id: number, key: string, value: number, step: number, triggers: readonly string[]): AnyRecord {
    return {
      ...node(id, key, { type: "numberStepper", value, step, uniform: true }),
      bindings: triggers.map((trigger) => ({ trigger, action: { name: "setGridSpacing", scope: "puzzle3d-play", version: 1 }, args: {}, capability: null })),
    };
  }

  describe("authored disclosure", () => {
    afterEach(cleanup);
    it.each(disclosures)("keeps $role content mounted and honours its initial state", ({ role, label, open: initial, axis }) => {
      const open = initial ?? true;
      const root = container(0, "details", role, label, [1]);
      root.component.defaultOpen = initial;
      root.layout = { kind: "stack", axis, gap: "none", padding: { all: "none" }, align: "stretch", justify: "start", grow: false, wrap: axis === "horizontal" };
      const view = mount([root, node(1, "value", { type: "text", value: "30 mm" })], 0);
      const toggle = view.getByRole("button", { name: label });
      const region = document.getElementById(toggle.getAttribute("aria-controls")!)!;
      const value = view.getByText("30 mm");
      expect(region.contains(value)).toBe(true);
      expect(region.hidden).toBe(!open);
      expect(toggle.getAttribute("aria-expanded")).toBe(String(open));
      toggle.focus();
      fireEvent.click(toggle);
      expect(region.hidden).toBe(open);
      expect(document.activeElement).toBe(toggle);
      expect(toggle.getAttribute("aria-expanded")).toBe(String(!open));
      fireEvent.click(toggle);
      expect(region.hidden).toBe(!open);
      expect(view.getByText("30 mm")).toBe(value);
    });
  });

  describe("authored group layout", () => {
    afterEach(cleanup);
    it("keeps the axis and wrap declared by each composite without gaps", async () => {
      for (const snapshot of await loadCompositeInputFixtures()) {
        const view = mount(snapshot.nodes, snapshot.root);
        for (const item of snapshot.nodes) {
          if (item.component.type !== "container" || !("axis" in item.layout) || ("role" in item.component && item.component.role === "field")) continue;
          const frame = view.container.querySelector<HTMLElement>(`[data-ui-node-id="${item.id}"]`)!;
          expect(frame.dataset.uiAxis, item.key).toBe(item.layout.axis);
          expect(frame.hasAttribute("data-shared-border-wrap"), item.key).toBe(item.layout.wrap);
          expect(frame.style.gap, item.key).toMatch(/^0(px)?$/);
          expect(frame.style.padding, item.key).toMatch(/^0(px)?$/);
        }
        view.unmount();
      }
    });
  });

  describe("activatable containers", () => {
    afterEach(cleanup);
    it.each(activation)("uses one shared frame for $key and disabled=$disabled", ({ key, disabled, count }) => {
      const store = new UiDocumentStore(SURFACE);
      const item = (id: number) => ({ ...container(id, "choice-" + id, "plain", "Choice", []), disabled, bindings: stepper(id, "choice", 0, 1, ["activate"]).bindings });
      const parent = { ...container(1, "choices", "plain", null, [2, 3]), layout: { kind: "stack", axis: "horizontal", gap: "sm", padding: { all: "sm" }, align: "stretch", justify: "start", grow: false, wrap: false } };
      store.loadSnapshot({ surface: SURFACE, revision: 1, root: 1, nodes: [parent, item(2), item(3)] });
      const onIntent = vitest.vi.fn();
      const view = render(createElement(UiNodeView, { store, id: 1, context: { store, onAction: () => {}, onIntent } }));
      const button = view.container.querySelector<HTMLElement>('[data-ui-node-key="choice-2"]')!;
      if (key === "click") fireEvent.click(button);
      else {
        fireEvent.keyDown(button, { key });
        fireEvent.keyDown(button, { key, repeat: true });
        fireEvent.keyUp(button, { key });
      }
      expect(onIntent).toHaveBeenCalledTimes(count);
      expect(button.tabIndex).toBe(disabled ? -1 : 0);
      expect(button.getAttribute("aria-label")).toBe("Choice");
      expect(button.getAttribute("aria-disabled")).toBe(String(disabled));
      expect(button.classList.contains("border")).toBe(false);
      expect(button.closest("[data-shared-border-cells]")).not.toBeNull();
    });
  });

  describe("🪜️ interpreted number steppers", () => {
    afterEach(() => cleanup());

    it("sends a +/− bump down the absolute `change` trigger a program that declares only `change` can actually receive, as ONE press", () => {
      const intents: any[] = [];
      const store = new UiDocumentStore(SURFACE);
      store.loadSnapshot({ surface: SURFACE, revision: 1, root: 1, nodes: [stepper(1, "spacing", 10, 0.5, ["change"])] });
      render(createElement(UiNodeView, { store, id: 1, context: { store, onAction: () => {}, onIntent: (intent: unknown) => void intents.push(intent) } }));
      const plus = document.querySelector('[data-slot="stepper-plus"]') as HTMLElement;
      expect(plus).not.toBeNull();
      fireEvent.pointerDown(plus);
      fireEvent.pointerUp(plus);
      expect(intents.map((intent) => intent.trigger)).toEqual(["change", "change"]);
      expect(intents.map((intent) => [intent.input.value, intent.input.commit])).toEqual([[10.5, false], [10.5, true]]);
      expect(intents[1].input.gesture).toBe(intents[0].input.gesture);
    });

    it("keeps the relative `delta` trigger for a program that declares it", () => {
      const intents: any[] = [];
      const store = new UiDocumentStore(SURFACE);
      store.loadSnapshot({ surface: SURFACE, revision: 1, root: 1, nodes: [stepper(1, "spacing", 10, 0.5, ["change", "delta"])] });
      render(createElement(UiNodeView, { store, id: 1, context: { store, onAction: () => {}, onIntent: (intent: unknown) => intents.push(intent) } }));
      const plus = document.querySelector('[data-slot="stepper-plus"]') as HTMLElement;
      fireEvent.pointerDown(plus);
      fireEvent.pointerUp(plus);
      expect(intents.length).toBe(1);
      expect(intents[0].trigger).toBe("delta");
      expect(intents[0].input).toBe(0.5);
    });
  });

  describe("🪪️ interpreted container ids", () => {
    afterEach(() => cleanup());

    it("renders a section's own authored id, namespaced by its surface", () => {
      mount([container(1, "puzzle3d-play-settings", "section", "Settings", [2]), node(2, "puzzle3d-play-settings.control", { type: "text", value: "body", emphasize: null, dataAttributes: null })], 1);
      const section = document.getElementById(`${SURFACE}/puzzle3d-play-settings`);
      expect(section).not.toBeNull();
      expect(section!.tagName.toLowerCase()).toBe("section");
      expect(document.querySelectorAll(`[id="${SURFACE}/puzzle3d-play-settings"]`).length).toBe(1);
    });

    it("renders a field row's own authored id and associates its label with the control id the row implies", () => {
      mount([container(1, "puzzle3d-play-settings.grid-spacing", "field", "Spacing", [2]), node(2, "puzzle3d-play-settings.grid-spacing.control", { type: "input", kind: "number", value: "10" })], 1);
      const field = document.getElementById(`${SURFACE}/puzzle3d-play-settings.grid-spacing`);
      expect(field).not.toBeNull();
      expect(field!.getAttribute("data-slot")).toBe("field");
      expect(field!.querySelector('[data-slot="field-label"]')!.getAttribute("for")).toBe(`${SURFACE}/puzzle3d-play-settings.grid-spacing.control`);
    });
  });

  describe("🃏️ interpreted card containers", () => {
    afterEach(() => cleanup());

    it("renders a `cardStack` as the React CardStack and a `card` as an OverviewCard named by its label with its description as the footer chip", () => {
      const body = (id: number, key: string) => node(id, key, { type: "text", value: key, emphasize: null, dataAttributes: null });
      const card = (id: number, key: string, label: string, description: string | null, children: readonly number[]) =>
        node(id, key, { type: "container", role: "card", label, description, required: null, error: null, defaultOpen: null, dropOverlay: null }, children);
      mount([container(1, "deck", "cardStack", null, [2, 4]), card(2, "first", "First", "Open", [3]), body(3, "first.body"), card(4, "second", "Second", null, [5]), body(5, "second.body")], 1);
      const stack = document.getElementById(`${SURFACE}/deck`);
      expect(stack).not.toBeNull();
      expect(stack!.hasAttribute("data-card-stack")).toBe(true);
      const cards = stack!.querySelectorAll("section[data-overview-card]");
      expect(cards.length).toBe(2);
      expect(cards[0]!.querySelector("h2")!.textContent).toBe("First");
      expect(cards[0]!.querySelector('[data-slot="window-chrome-footer"]')!.textContent).toBe("Open");
      expect(cards[1]!.querySelector("h2")!.textContent).toBe("Second");
      expect(cards[1]!.querySelector('[data-slot="window-chrome-footer"]')?.textContent ?? "").toBe("");
      expect(cards[0]!.getAttribute("aria-labelledby")).toBe(cards[0]!.querySelector("h2")!.id);
    });
  });

  describe("🪟️ interpreted surface retirement", () => {
    afterEach(() => cleanup());

    it("validates the shared retained surface lifetime contract", () => {
      const view = mount([container(1, "lifetime-probe", "section", "Lifetime", [2]), node(2, "lifetime-value", { type: "text", value: lifetime.silentBlurCommit.initialValue, emphasize: null, dataAttributes: null })], 1);
      expect(document.getElementById(`${SURFACE}/lifetime-probe`)).not.toBeNull();
      view.unmount();
      expect(document.getElementById(`${SURFACE}/lifetime-probe`)).toBeNull();
    });

    it("silently unmounts focused drafts and rejects detached predecessors through repeated same-id mounts", () => {
      const intents: unknown[] = [];
      let previous: HTMLInputElement | undefined;
      for (let index = 0; index < lifetime.sequentialMounts; index += 1) {
        const store = new UiDocumentStore(SURFACE);
        const inputRecord = {
          ...node(1, "retained-draft", { type: "input", kind: "text", value: lifetime.silentBlurCommit.initialValue, commit: "blur" }),
          bindings: [{ trigger: "commit", action: { name: "setDriverSaveLabel", scope: "framework", version: 1 }, args: {}, capability: null }],
        };
        store.loadSnapshot({ surface: SURFACE, revision: 1, root: 1, nodes: [inputRecord] });
        const view = render(createElement(UiNodeView, { store, id: 1, context: { store, onAction: () => {}, onIntent: (intent: unknown) => intents.push(intent) } }));
        const input = view.container.querySelector("input") as HTMLInputElement;
        expect(input).not.toBeNull();
        if (previous && lifetime.sameIdSuccessor.rejectPreviousIdentity) {
          fireEvent.blur(previous);
          expect(intents).toHaveLength(lifetime.silentBlurCommit.actions);
        }
        fireEvent.focus(input);
        fireEvent.change(input, { target: { value: lifetime.silentBlurCommit.draft } });
        expect(input.value).toBe(lifetime.silentBlurCommit.draft);
        if (lifetime.sameIdSuccessor.preserveSuccessor) expect(input.isConnected).toBe(true);
        view.unmount();
        expect(view.container.querySelectorAll("input")).toHaveLength(lifetime.closedSurfaces);
        expect(intents).toHaveLength(lifetime.silentBlurCommit.actions);
        previous = input;
      }
    });
  });

  //#region 🪪️RetainedSurfaceHost
  const retention = await loadSurfaceHostRetentionFixture();
  const { uiSiblingReactKeys, uiChildReactKeys } = dependencies;

  /** 🪪️ Projects one fixture body onto the authored `BuiltNode` tree the shell loads into a window's
   * store. `tree`/`treeSection`/`treeItem` carry their real contract payloads so the fixture's node
   * numbering is the numbering the running app mints, not an approximation of it. */
  function builtFromFixture(spec: AnyRecord): AnyRecord {
    const base = { key: spec.key, layout: { kind: "leaf", width: "hug", height: "hug" }, style: TEST_STYLE, activity: "idle", disabled: false, accessibility: TEST_ACCESSIBILITY, bindings: [], menu: null, children: (spec.children ?? []).map(builtFromFixture) };
    switch (spec.component) {
      case "container":
        return { ...base, component: { type: "container", role: "plain", label: null, description: null, required: null, error: null, defaultOpen: null, dropOverlay: null } };
      case "tree":
        return { ...base, component: { type: "tree", interactionDomain: null } };
      case "treeSection":
        return { ...base, component: { type: "treeSection", label: spec.key, defaultOpen: true, headerToolbar: null, window: null } };
      case "treeItem":
        return { ...base, component: { type: "treeItem", label: spec.key, description: null, icon: null, defaultOpen: true, draggable: null, dragData: null, dimmed: null, selected: null, window: null, granularity: null, rowActions: [], target: null } };
      case "surface":
        return { ...base, component: { type: "surface", kind: "node-graph", docSchema: "flow.graph@1", doc: { bytes: [] }, bindings: [] } };
      default:
        throw new Error(`unmapped fixture component ${String(spec.component)}`);
    }
  }

  describe("🪪️ sibling reconciliation keys", () => {
    for (const sample of retention.siblingKeyCases) {
      it(`${sample.name} — ${sample.why}`, () => {
        expect(uiSiblingReactKeys(sample.siblings)).toEqual(sample.expected);
      });
    }

    it("resolves a child-id run against the live document state, and keeps a dangling id addressable", () => {
      const store = new UiDocumentStore(retention.surface);
      store.loadSnapshot({ surface: retention.surface, revision: 1, root: 1, nodes: [container(1, "body", "plain", null, [2]), node(2, "kept", { type: "text", value: "x", emphasize: null, dataAttributes: null })] });
      expect(uiChildReactKeys(store.getState(), [2, 404])).toEqual(["k:kept", "#404"]);
    });
  });

  /** 🪪️ The retention law this whole fixture exists for. `builtNodeToSnapshot` renumbers by pre-order
   * DFS, so a refresh that grows the outline tree moves the node-graph surface — measured on
   * `window:procedural-main`, id 30 → 34 and its container 29 → 33. Reconciliation keyed on that
   * number unmounted the surface subtree and React built a NEW DOM element for it, which on the live
   * page meant a second wasm flow session, a second canvas and a second wasm-side surface. DOM node
   * identity is the proof: a remount cannot preserve it, and a re-render cannot lose it. */
  describe("🪪️ retained surface host across refreshes", () => {
    let retireHosts: (() => void) | undefined;
    afterEach(() => { cleanup(); retireHosts?.(); retireHosts = undefined; });

    it("renumbers the surface exactly as the running app does — the hazard the law defends against is real", async () => {
      const { builtNodeToSnapshot } = await import("../../../📃️UiDocumentStore/🟦️.tsx");
      const mintedIds: number[] = [];
      const nodeCounts: number[] = [];
      for (const refresh of retention.refreshes) {
        const snapshot = builtNodeToSnapshot(retention.surface, builtFromFixture(refresh.body) as any);
        nodeCounts.push(snapshot.nodes.length);
        mintedIds.push(snapshot.nodes.find((record: AnyRecord) => record.key === retention.surfaceKey)!.id);
      }
      expect(nodeCounts).toEqual(retention.expected.bodyNodeCountByRefresh);
      expect(mintedIds, "a fixture whose surface never renumbers would make the retention law below vacuous").toEqual(retention.expected.surfaceNodeIdByRefresh);
      expect(new Set(mintedIds).size).toBeGreaterThan(1);
    });

    it(`keeps ONE surface host across ${retention.refreshes.length} refreshes with changing status maps`, async () => {
      const { builtNodeToSnapshot } = await import("../../../📃️UiDocumentStore/🟦️.tsx");
      const { act } = await import("react");
      const { NodeGraphHost } = await import("@semio-tech/framework-os-node-graph-rs/index");
      const { registerComponentSceneHostV1 } = await import("../../🗺️element-host-registry/🟦️.ts");
      retireHosts = registerComponentSceneHostV1("node-graph", () => NodeGraphHost);
      const store = new UiDocumentStore(retention.surface);
      const load=(index:number)=>{const refresh=retention.refreshes[index];if(!refresh)throw Error("Authored container refresh required");return act(()=>{store.loadSnapshot(builtNodeToSnapshot(retention.surface,builtFromFixture(refresh.body) as any));});};
      load(0);
      const view = render(createElement(UiNodeView, { store, id: store.getState().root, context: { store, onAction: () => {}, onIntent: () => {} } }));
      const canvasAt = () => document.getElementById(retention.expected.canvasDomId);
      const hostAt = () => view.container.querySelector(".semio-node-graph-empty");
      const firstCanvas = canvasAt();
      const firstHost = hostAt();
      expect(firstCanvas, "the canvas container must render under its authored DOM id").not.toBeNull();
      expect(firstHost, "the node-graph host must render under the surface node").not.toBeNull();
      const mintedAt=(index:number)=>{const id=retention.expected.surfaceNodeIdByRefresh[index];if(id===undefined)throw Error("Authored surface node identity required");return String(id-1);};
      expect(firstCanvas!.getAttribute("data-ui-node-id")).toBe(mintedAt(0));
      for (let index = 1; index < retention.refreshes.length; index += 1) {
        const refresh = retention.refreshes[index];if(!refresh)throw Error("Authored container refresh required");
        load(index);
        expect(canvasAt()!.getAttribute("data-ui-node-id"), `refresh "${refresh.name}" never reached the DOM`).toBe(mintedAt(index));
        expect(canvasAt(), `refresh "${refresh.name}" replaced the canvas container's DOM element — the surface host was unmounted and rebuilt`).toBe(firstCanvas);
        expect(hostAt(), `refresh "${refresh.name}" replaced the node-graph host's DOM element`).toBe(firstHost);
        expect(canvasAt()!.id, "the authored DOM id must survive every renumbering").toBe(retention.expected.canvasDomId);
      }
      expect(view.container.querySelectorAll(".semio-node-graph-empty").length, "exactly one node-graph host, never a second one left beside the first").toBe(retention.expected.surfaceHostMounts);
      view.unmount();
    });
  });
  //#endregion 🪪️RetainedSurfaceHost

  //#region 🔠️Headings
  describe("🔠️ heading text", () => {
    afterEach(() => cleanup());

    it("renders a text component with a heading level as the matching real heading element and keeps plain text a paragraph", () => {
      const root = container(0, "root", "plain", null, [1, 2, 3, 4]);
      const view = mount([
        root,
        node(1, "title", { type: "text", value: "Pages", emphasize: true, dataAttributes: null, headingLevel: 2 }),
        node(2, "deep", { type: "text", value: "Deep", emphasize: null, dataAttributes: null, headingLevel: 6 }),
        node(3, "body", { type: "text", value: "Body", emphasize: null, dataAttributes: null }),
        node(4, "clamped", { type: "text", value: "Clamped", emphasize: null, dataAttributes: null, headingLevel: 9 }),
      ], 0);
      const heading = (key: string) => view.container.querySelector(`[data-ui-node-key="${key}"]`) as HTMLElement;
      expect(heading("title").tagName).toBe("H2");
      expect(heading("title").textContent).toBe("Pages");
      expect(heading("deep").tagName).toBe("H6");
      expect(heading("clamped").tagName).toBe("H6");
      expect(heading("body").tagName).toBe("P");
      expect([...view.container.querySelectorAll("h1,h2,h3,h4,h5,h6")].map((element) => element.textContent)).toEqual(["Pages", "Deep", "Clamped"]);
    });
  });
  //#endregion 🔠️Headings
}
