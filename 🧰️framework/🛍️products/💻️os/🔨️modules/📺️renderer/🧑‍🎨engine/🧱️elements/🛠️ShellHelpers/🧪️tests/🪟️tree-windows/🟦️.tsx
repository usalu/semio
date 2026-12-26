// #region 🧲️Header
/** 🪟️ The host's half of the virtualised panel tree (🎫️ 26/09/16
 * ARTIFACT-TREE-VIRTUALISED-STREAMING, 📓️design-virtualised-tree.md §6.3): the refresh scheduler's
 * three timing rules, and `uiNodeToTreePanelConfig` handing host-owned expansion to the guest tree. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { afterEach, describe, expect, it } from "vitest";
import { createElement, Fragment } from "react";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import type { BuiltNode } from "@semio-tech/framework";
import { TREE_WINDOW_PATH_SEPARATOR } from "@semio-tech/ui-react";
import { parseResolvedPluginViewState } from "@semio-tech/framework";
import {
  createTreeWindowContextV1,
  createTreeWindowSchedulerV1,
  uiNodeToTreePanelConfig,
  type TreeWindowHostV1
} from "../../🌳️tree-windows/🟦️.tsx";
import { createTreeWindowReporterV1 } from "../../../🗣️Interpreter/🪟️tree-windows/🟦️.ts";
import reportsFixture from "@semio-tech/framework-os/modules/renderer/engine/testing/fixtures/body-window-reports.json";
import Ajv2020 from "ajv/dist/2020";
// #endregion 🔌️Adapters

//#region 🧱️Fixtures
type AnyRecord = Record<string, any>;

const TEST_LAYOUT = { kind: "leaf", width: "hug", height: "hug" } as const;
const TEST_STYLE = { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" } as const;
const TEST_ACCESSIBILITY = { label: null, description: null, live: "off", shortcut: null, hidden: false } as const;

function builtNode(key: string, component: AnyRecord, children: readonly AnyRecord[] = []): BuiltNode {
  return { key, component, layout: TEST_LAYOUT, style: TEST_STYLE, activity: "idle", disabled: false, transition: null, accessibility: TEST_ACCESSIBILITY, bindings: [], menu: null, children: [...children] } as unknown as BuiltNode;
}

function outlinerBody(): BuiltNode {
  return builtNode("outliner", { type: "tree", interactionDomain: null }, [
    builtNode("outliner.objects", { type: "treeSection", label: "Objects", defaultOpen: true, headerToolbar: null, window: { rowExtent: "standard", total: 3, offset: 0 } }, [
      builtNode("seed-left-001", { type: "treeItem", label: "Seed Left", description: null, icon: null, defaultOpen: null, draggable: null, dragData: null, dimmed: null, selected: null, window: null, granularity: null, rowActions: [], target: null }),
    ]),
  ]);
}

/** 🪟️ A deterministic clock for the trailing debounce — no timers, no `vi.useFakeTimers`. */
function manualTimers() {
  const queue: { handle: number; run: () => void; delay: number }[] = [];
  let next = 1;
  return {
    setTimer: (run: () => void, delay = 0) => {
      const handle = next++;
      queue.push({ handle, run, delay });
      return handle;
    },
    clearTimer: (handle: unknown) => {
      const index = queue.findIndex((entry) => entry.handle === handle);
      if (index >= 0) queue.splice(index, 1);
    },
    pending: () => queue.length,
    delays: () => queue.map(entry => entry.delay),
    fire: () => {
      const entry = queue.shift();
      entry?.run();
    },
  };
}

function hostFor(openStates: Readonly<Record<string, boolean>>, sink: { readonly opens: [string, string, boolean][] }): TreeWindowHostV1 {
  return {
    openStatesFor: () => openStates,
    setOpen: (bodyKey, nodeKey, open) => sink.opens.push([bodyKey, nodeKey, open]),
    reportWindows: () => {},
  };
}
//#endregion 🧱️Fixtures

//#region ⏱️Scheduling
describe("🪟️ tree window scheduler", () => {
  it("marks a resource page request as the continuation of a publication, and no other refresh", async () => {
    const asked: [string, boolean][] = [];
    const scheduler = createTreeWindowSchedulerV1({ refresh: (body, continuation) => asked.push([body, continuation]) });
    scheduler.setFormPage("body", "framework.resource.v1.0000000000000001.0000000000000002.4", 1);
    await Promise.resolve();
    scheduler.settled("body");
    scheduler.setOpen("tree", "node", true);
    expect(asked).toEqual([["body", true], ["tree", false]]);
  });

  it("defers only subsequent resource pages for the saved body and releases the latest request", async () => {
    const timers = manualTimers();
    const refreshed: string[] = [];
    const scheduler = createTreeWindowSchedulerV1({ refresh: body => refreshed.push(body), ...timers });
    const resource = "framework.resource.v1.0000000000000001.0000000000000002.4";
    const release = scheduler.deferResourceContinuations(["saved"]);
    scheduler.setFormPage("saved", resource, 1);
    await Promise.resolve();
    expect(refreshed).toEqual(["saved"]);
    scheduler.settled("saved");
    scheduler.setFormPage("saved", resource, 2);
    expect(timers.delays()).toEqual([20_000]);
    scheduler.setFormPage("other", resource, 1);
    await Promise.resolve();
    expect(refreshed).toEqual(["saved", "other"]);
    scheduler.settled("other");
    scheduler.setFormPage("saved", resource, 3);
    timers.fire();
    expect(refreshed).toEqual(["saved", "other", "saved"]);
    expect(scheduler.viewStateFields().treeWindows).toContainEqual({ bodyKey: "saved", nodeKey: resource, offset: 3, rows: 1 });
    scheduler.settled("saved");
    scheduler.setFormPage("saved", resource, 4);
    scheduler.setOpen("saved", "section", true);
    expect(refreshed).toHaveLength(4);
    scheduler.settled("saved");
    scheduler.setFormPage("saved", resource, 0);
    release();
    expect(refreshed).toHaveLength(5);
    expect(timers.pending()).toBe(0);
  });

  it("does not defer the first page of a new scene resource", async () => {
    const timers = manualTimers();
    const refreshed: string[] = [];
    const scheduler = createTreeWindowSchedulerV1({ refresh: body => refreshed.push(body), ...timers });
    const first = "framework.resource.v1.0000000000000001.0000000000000002.4";
    const second = "framework.resource.v1.0000000000000003.0000000000000004.4";
    const release = scheduler.deferResourceContinuations(["body"]);
    scheduler.setFormPage("body", first, 1);
    await Promise.resolve();
    scheduler.settled("body");
    scheduler.setFormPage("body", first, 2);
    scheduler.setFormPage("body", first, 0);
    scheduler.setFormPage("body", second, 1);
    await Promise.resolve();
    expect(refreshed).toEqual(["body", "body"]);
    expect(timers.pending()).toBe(0);
    release();
  });

  it("does not let a retired save release a new resource lease after reset", async () => {
    const timers = manualTimers();
    const refreshed: string[] = [];
    const scheduler = createTreeWindowSchedulerV1({ refresh: body => refreshed.push(body), ...timers });
    const resource = "framework.resource.v1.0000000000000001.0000000000000002.4";
    const old = scheduler.deferResourceContinuations(["body"]);
    scheduler.reset();
    const current = scheduler.deferResourceContinuations(["body"]);
    scheduler.setFormPage("body", resource, 1);
    await Promise.resolve();
    scheduler.settled("body");
    scheduler.setFormPage("body", resource, 2);
    old();
    expect(refreshed).toEqual(["body"]);
    current();
    expect(refreshed).toEqual(["body", "body"]);
    expect(timers.pending()).toBe(0);
  });
  it("coalesces resource switches without delaying ordinary actions or reviving reset work", async () => {
    const snapshots: unknown[] = [];
    const scheduler = createTreeWindowSchedulerV1({ refresh: () => snapshots.push(scheduler.viewStateFields().treeWindows ?? []) });
    const first = "framework.resource.v1.0000000000000001.0000000000000002.4";
    const second = "framework.resource.v1.0000000000000003.0000000000000004.4";
    scheduler.setFormPage("body", first, 1);
    expect(snapshots).toEqual([]);
    await Promise.resolve();
    expect(snapshots).toEqual([[{ bodyKey: "body", nodeKey: first, offset: 1, rows: 1 }]]);
    scheduler.settled("body");
    scheduler.setFormPage("body", first, 0);
    scheduler.setFormPage("body", second, 1);
    expect(snapshots).toHaveLength(1);
    await Promise.resolve();
    expect(snapshots[1]).toEqual([{ bodyKey: "body", nodeKey: second, offset: 1, rows: 1 }]);
    scheduler.setFormPage("body", second, 2);
    scheduler.settled("body");
    expect(snapshots).toHaveLength(2);
    await Promise.resolve();
    expect(snapshots[2]).toEqual([{ bodyKey: "body", nodeKey: second, offset: 2, rows: 1 }]);
    scheduler.settled("body");
    scheduler.setFormPage("body", second, 0);
    scheduler.reset();
    await Promise.resolve();
    expect(snapshots).toHaveLength(3);
    scheduler.setFormPage("body", "ordinary-form", 1);
    expect(snapshots).toHaveLength(4);
    scheduler.settled("body");
    scheduler.setOpen("body", "section", true);
    expect(snapshots).toHaveLength(5);
  });

  it("reads current disclosure state through a stable body channel", () => {
    const law = reportsFixture.disclosure;
    let open: Readonly<Record<string, boolean>> = {};
    const context = createTreeWindowContextV1(law.body, {
      openStatesFor: () => open,
      setOpen: (_body, key, value) => { open = { ...open, [key]: value }; },
      reportWindows: () => {},
    });
    expect(context.openStates[law.node]).toBeUndefined();
    context.setOpen(law.node, law.opened);
    expect(context.openStates[law.node]).toBe(law.opened);
    context.setOpen(law.node, law.closed);
    expect(context.openStates[law.node]).toBe(law.closed);
  });

  it("tells every subscribed tree of the body about a disclosure toggle, whatever the guest answers to it", () => {
    const law = reportsFixture.disclosure;
    const context = createTreeWindowContextV1(law.body, { openStatesFor: () => ({}), setOpen: () => {}, reportWindows: () => {} });
    const heard: number[] = [];
    const unsubscribe = context.subscribe!(() => heard.push(context.revision!()));
    context.setOpen(law.node, law.opened);
    context.setOpen(law.node, law.closed);
    unsubscribe();
    context.setOpen(law.node, law.opened);
    expect(heard).toEqual([1, 2]);
    expect(context.revision!()).toBe(3);
  });

  it("merges sibling observers into a whole-body report and retires only the unmounted source", () => {
    const reports: { keys: string[]; viewport: number }[] = [];
    const reporter = createTreeWindowReporterV1((requests, viewport) => reports.push({ keys: requests.map((row) => row.nodeKey).sort(), viewport }));
    const header = {};
    const body = {};
    reporter.publish(header, [reportsFixture.header], reportsFixture.headerViewportRows);
    reporter.publish(body, [reportsFixture.body], reportsFixture.bodyViewportRows);
    expect(reports.at(-1)).toEqual({ keys: reportsFixture.mergedKeys, viewport: reportsFixture.bodyViewportRows });
    reporter.publish(body, [reportsFixture.shiftedBody], reportsFixture.bodyViewportRows);
    expect(reports.at(-1)?.keys).toEqual(reportsFixture.mergedKeys);
    reporter.remove(body);
    expect(reports.at(-1)).toEqual({ keys: reportsFixture.remainingKeys, viewport: reportsFixture.headerViewportRows });
    reporter.remove(header);
    expect(reports.at(-1)?.keys).toEqual([]);
  });

  it("sends an open toggle immediately and coalesces window reports onto the trailing edge", () => {
    const refreshed: string[] = [];
    const timers = manualTimers();
    const scheduler = createTreeWindowSchedulerV1({ refresh: (bodyKey) => refreshed.push(bodyKey), setTimer: timers.setTimer, clearTimer: timers.clearTimer });

    scheduler.setOpen("outliner", "outliner.objects", true);
    expect(refreshed).toEqual(["outliner"]);
    expect(timers.pending()).toBe(0);
    scheduler.settled("outliner");

    scheduler.reportWindows("outliner", [{ nodeKey: "outliner.objects", offset: 0, rows: 40 }], 32);
    scheduler.reportWindows("outliner", [{ nodeKey: "outliner.objects", offset: 8, rows: 40 }], 32);
    scheduler.reportWindows("outliner", [{ nodeKey: "outliner.objects", offset: 96, rows: 40 }], 32);
    expect(refreshed).toEqual(["outliner"]);
    expect(timers.pending()).toBe(1);
    timers.fire();
    expect(refreshed).toEqual(["outliner", "outliner"]);
    expect(scheduler.viewStateFields().treeWindows).toEqual([{ bodyKey: "outliner", nodeKey: "outliner.objects", open: true, offset: 96, rows: 40 }]);
    expect(scheduler.viewStateFields().treeViewportRows).toBe(32);
  });

  it("drops a body's queued window refresh that a full refresh stamped before it covered, and keeps one that moved after", () => {
    const refreshed: string[] = [];
    const timers = manualTimers();
    const scheduler = createTreeWindowSchedulerV1({ refresh: (bodyKey) => refreshed.push(bodyKey), setTimer: timers.setTimer, clearTimer: timers.clearTimer });
    scheduler.reportWindows("outliner", [{ nodeKey: "outliner.objects", offset: 0, rows: 40 }], 32);
    scheduler.reportWindows("layers", [{ nodeKey: "layers.all", offset: 0, rows: 40 }], 32);
    const stamp = scheduler.stamp();
    scheduler.reportWindows("layers", [{ nodeKey: "layers.all", offset: 8, rows: 40 }], 32);
    scheduler.markCovered(["outliner", "layers"], stamp);
    timers.fire();
    expect(refreshed).toEqual(["layers"]);
    expect(scheduler.stamp()).toBeGreaterThan(stamp);
  });

  it("re-reports a report that changed nothing not at all, and never schedules for it", () => {
    const refreshed: string[] = [];
    const timers = manualTimers();
    const scheduler = createTreeWindowSchedulerV1({ refresh: (bodyKey) => refreshed.push(bodyKey), setTimer: timers.setTimer, clearTimer: timers.clearTimer });
    scheduler.reportWindows("outliner", [{ nodeKey: "objects", offset: 0, rows: 40 }], 32);
    timers.fire();
    scheduler.settled("outliner");
    scheduler.reportWindows("outliner", [{ nodeKey: "objects", offset: 0, rows: 40 }], 32);
    expect(timers.pending()).toBe(0);
    expect(refreshed).toEqual(["outliner"]);
  });

  it("keeps one refresh per body in flight and re-sends the LATEST state when it settles", () => {
    const refreshed: string[] = [];
    const timers = manualTimers();
    const scheduler = createTreeWindowSchedulerV1({ refresh: (bodyKey) => refreshed.push(bodyKey), setTimer: timers.setTimer, clearTimer: timers.clearTimer });
    scheduler.setOpen("outliner", "a", true);
    expect(refreshed).toEqual(["outliner"]);
    scheduler.setOpen("outliner", "b", true);
    scheduler.setOpen("outliner", "c", true);
    expect(refreshed).toEqual(["outliner"]);
    scheduler.settled("outliner");
    expect(refreshed).toEqual(["outliner", "outliner"]);
    expect(scheduler.viewStateFields().treeWindows?.map((request) => request.nodeKey)).toEqual(["a", "b", "c"]);
    expect(scheduler.viewStateFields().treeWindows?.every((request) => request.rows === 33)).toBe(true);
    scheduler.settled("outliner");
    expect(refreshed).toEqual(["outliner", "outliner"]);
  });

  it("F14: a freshly opened container asks only for the node ledger the measured windows leave, so it never starves the visible ones", () => {
    const scheduler = createTreeWindowSchedulerV1({ refresh: () => {}, setTimer: manualTimers().setTimer, clearTimer: manualTimers().clearTimer });
    scheduler.reportWindows("outliner", [{ nodeKey: "cases", offset: 0, rows: 90 }, { nodeKey: "nodes", offset: 0, rows: 10 }], 32);
    scheduler.setOpen("outliner", "materials", true);
    const windows = scheduler.viewStateFields().treeWindows!;
    expect(windows.find((request) => request.nodeKey === "cases")?.rows).toBe(90);
    expect(windows.find((request) => request.nodeKey === "materials")?.rows).toBe(1);
    const cost = windows.reduce((carry, request) => carry + 1 + request.rows, 0);
    expect(cost).toBeLessThanOrEqual(103 + 1);
  });

  /** 🧯️ 📓️s3-review-streaming-loop.md §3: an open container the reader has scrolled PAST used to look
   * exactly like one they had just opened, so it asked for a whole viewport of rows nobody was looking at —
   * out of the same body budget the visible containers were competing for — and forgot where it had been
   * scrolled to. The observer reports the whole body, so "off screen" arrives as `rows: 0` at the offset it
   * already holds, and the first-paint fallback speaks only for a container that is not in the body yet. */
  it("asks an off-screen container for no rows at the offset it already holds, and only a never-measured one for a viewport", () => {
    const timers = manualTimers();
    const scheduler = createTreeWindowSchedulerV1({ refresh: () => {}, setTimer: timers.setTimer, clearTimer: timers.clearTimer });
    scheduler.setOpen("outliner", "just-opened", true);
    scheduler.settled("outliner");
    scheduler.reportWindows(
      "outliner",
      [
        { nodeKey: "on-screen", offset: 40, rows: 26 },
        { nodeKey: "scrolled-past", offset: 96, rows: 0 },
      ],
      20,
    );
    timers.fire();

    expect(scheduler.viewStateFields().treeWindows).toEqual([
      { bodyKey: "outliner", nodeKey: "just-opened", open: true, offset: 0, rows: 20 },
      { bodyKey: "outliner", nodeKey: "on-screen", open: true, offset: 40, rows: 26 },
      { bodyKey: "outliner", nodeKey: "scrolled-past", open: true, offset: 96, rows: 0 },
    ]);
  });

  it("never lets a report in flight re-open a container the reader has just folded", () => {
    const timers = manualTimers();
    const scheduler = createTreeWindowSchedulerV1({ refresh: () => {}, setTimer: timers.setTimer, clearTimer: timers.clearTimer });
    scheduler.setOpen("outliner", "objects", false);
    scheduler.settled("outliner");
    scheduler.reportWindows("outliner", [{ nodeKey: "objects", offset: 0, rows: 26 }], 20);
    timers.fire();

    expect(scheduler.viewStateFields().treeWindows).toEqual([{ bodyKey: "outliner", nodeKey: "objects", open: false, offset: 0, rows: 26 }]);
    expect(scheduler.openStatesFor("outliner")).toEqual({ objects: false });
  });

  it("forgets a container that has left the body, because the report is the whole body", () => {
    const timers = manualTimers();
    const scheduler = createTreeWindowSchedulerV1({ refresh: () => {}, setTimer: timers.setTimer, clearTimer: timers.clearTimer });
    scheduler.reportWindows("outliner", [{ nodeKey: "old-doc.a", offset: 12, rows: 20 }], 20);
    timers.fire();
    scheduler.settled("outliner");
    scheduler.reportWindows("outliner", [{ nodeKey: "new-doc.a", offset: 0, rows: 20 }], 20);
    timers.fire();

    expect(scheduler.viewStateFields().treeWindows?.map((request) => [request.nodeKey, request.rows])).toEqual([
      ["new-doc.a", 20],
      ["old-doc.a", 0],
    ]);

    scheduler.setOpen("outliner", "old-doc.a", false);
    scheduler.setOpen("outliner", "old-doc.a", true);
    expect(scheduler.viewStateFields().treeWindows?.find((request) => request.nodeKey === "old-doc.a")?.rows).toBe(20);
  });

  /** 🚧️ The law that was missing when the fem3d House lane went down: a window path crosses the wasm boundary
   * inside the view context, which is admitted as ONE object — so anything the scheduler emits must already
   * satisfy `parseResolvedPluginViewState`. A nested path with the control character U+001F took the whole
   * crossing with it: every `refreshUi` answered `view context: invalid identifier` and every unrelated
   * `interactionSelect` was refused. This runs the REAL parser over the scheduler's own output. */
  it("emits a nested path the real view-context parser admits", () => {
    const timers = manualTimers();
    const scheduler = createTreeWindowSchedulerV1({ refresh: () => {}, setTimer: timers.setTimer, clearTimer: timers.clearTimer });
    const nested = `fem3d-play-artifact.load-cases${TREE_WINDOW_PATH_SEPARATOR}dead`;
    scheduler.reportWindows("window:fem3d-model/artifact", [{ nodeKey: nested, offset: 0, rows: 26 }], 20);
    timers.fire();
    const fields = scheduler.viewStateFields();
    expect(fields.treeWindows?.map((request) => request.nodeKey)).toEqual([nested]);

    const admitted = parseResolvedPluginViewState({ locale: "en", terminology: "native", ...fields });

    expect(admitted.treeWindows?.[0]?.nodeKey).toBe(nested);
  });

  it("drops an unsendable path instead of taking the whole view context down with it", () => {
    const timers = manualTimers();
    const scheduler = createTreeWindowSchedulerV1({ refresh: () => {}, setTimer: timers.setTimer, clearTimer: timers.clearTimer });
    const messages: string[] = [];
    const original = console.error;
    console.error = (...args: unknown[]) => void messages.push(String(args[0]));
    try {
      scheduler.reportWindows(
        "outliner",
        [
          { nodeKey: "fine", offset: 0, rows: 10 },
          { nodeKey: `bad\u001fpath`, offset: 0, rows: 10 },
          { nodeKey: "x".repeat(257), offset: 0, rows: 10 },
        ],
        20,
      );
      timers.fire();
      const fields = scheduler.viewStateFields();

      expect(fields.treeWindows?.map((request) => request.nodeKey)).toEqual(["fine"]);
      expect(() => parseResolvedPluginViewState({ locale: "en", terminology: "native", ...fields })).not.toThrow();
      scheduler.viewStateFields();
      expect(messages.filter((message) => message.includes("[tree-window] unsendable path")).length).toBe(2);
    } finally {
      console.error = original;
    }
  });

  it("drops every body's state on reset, so a session switch never asks a new guest about old containers", () => {
    const scheduler = createTreeWindowSchedulerV1({ refresh: () => {}, setTimer: manualTimers().setTimer, clearTimer: () => {} });
    scheduler.setOpen("outliner", "a", true);
    scheduler.settled("outliner");
    scheduler.reset();
    expect(scheduler.viewStateFields()).toEqual({});
    expect(scheduler.openStatesFor("outliner")).toEqual({});
  });
});
//#endregion ⏱️Scheduling

//#region 🌲️PanelBody
describe("🪟️ panel body tree window context", () => {
  afterEach(() => cleanup());

  const sectionState = (container: Element) => container.querySelector('[data-slot="tree-section-row"]')?.getAttribute("data-state");

  it("renders a host-closed container closed although the author defaulted it open", () => {
    const sink = { opens: [] as [string, string, boolean][] };
    const open = uiNodeToTreePanelConfig(outlinerBody(), () => {}, "outliner", hostFor({ "outliner.objects": true }, sink));
    const shown = render(createElement(Fragment, null, open.emptyState));
    expect(sectionState(shown.container)).toBe("open");
    expect(shown.container.textContent).toContain("Seed Left");
    cleanup();
    const closed = uiNodeToTreePanelConfig(outlinerBody(), () => {}, "outliner", hostFor({ "outliner.objects": false }, sink));
    const hidden = render(createElement(Fragment, null, closed.emptyState));
    expect(hidden.container.textContent).toContain("Objects");
    expect(sectionState(hidden.container)).toBe("closed");
  });

  it("reports a fold toggle back under the AUTHORED node key, not the surface-prefixed DOM id", () => {
    const sink = { opens: [] as [string, string, boolean][] };
    const config = uiNodeToTreePanelConfig(outlinerBody(), () => {}, "outliner", hostFor({ "outliner.objects": true }, sink));
    const rendered = render(createElement(Fragment, null, config.emptyState));
    const row = rendered.container.querySelector('[data-slot="tree-section-row"]');
    expect(row).toBeTruthy();
    fireEvent.click(row as Element);
    expect(sink.opens.length).toBeGreaterThan(0);
    expect(new Set(sink.opens.map((entry) => JSON.stringify(entry)))).toEqual(new Set([JSON.stringify(["outliner", "outliner.objects", false])]));
  });

  /** 🔑️ The same node key under two parents is two windows — `📐️cad` builds one `object.id` under four pane
   * sections and that key is also the pick target id, so it cannot be namespaced
   * (📓️f2-sdk-body-node-ledger.md §10). Host-owned expansion therefore keys by PATH. */
  it("folds one of two containers that share a node key, by path, and leaves its twin open", () => {
    const sink = { opens: [] as [string, string, boolean][] };
    const shared = (parent: string) =>
      builtNode(parent, { type: "treeSection", label: parent, defaultOpen: true, headerToolbar: null, window: { rowExtent: "standard", total: 2, offset: 0 } }, [
        builtNode("shared", { type: "treeItem", label: "Shared", description: null, icon: null, defaultOpen: true, draggable: null, dragData: null, dimmed: null, selected: null, granularity: null, rowActions: [], target: null, window: { rowExtent: "standard", total: 1, offset: 0 } }, [
          builtNode(`${parent}.shared.0`, { type: "treeItem", label: `${parent} child`, description: null, icon: null, defaultOpen: null, draggable: null, dragData: null, dimmed: null, selected: null, window: null, granularity: null, rowActions: [], target: null }),
        ]),
      ]);
    const body = builtNode("outliner", { type: "tree", interactionDomain: null }, [shared("left"), shared("right")]);
    const closedLeft = { [`left${TREE_WINDOW_PATH_SEPARATOR}shared`]: false, [`right${TREE_WINDOW_PATH_SEPARATOR}shared`]: true };

    const config = uiNodeToTreePanelConfig(body, () => {}, "outliner", hostFor(closedLeft, sink));
    const rendered = render(createElement(Fragment, null, config.emptyState));

    const paths = Array.from(rendered.container.querySelectorAll("[data-tree-window-path]")).map((element) => element.getAttribute("data-tree-window-path"));
    expect(paths).toEqual(["left", "right", `right${TREE_WINDOW_PATH_SEPARATOR}shared`]);
    expect(rendered.container.textContent).not.toContain("left child");
    expect(rendered.container.textContent).toContain("right child");

    const groups = rendered.container.querySelectorAll('[data-tree-row-kind="group"]');
    expect(groups.length).toBe(2);
    fireEvent.click((groups[1] as Element).querySelector("button") as Element);
    expect(new Set(sink.opens.map((entry) => entry[1]))).toEqual(new Set([`right${TREE_WINDOW_PATH_SEPARATOR}shared`]));
  });

  it("leaves the tree uncontrolled when no host channel is provided", () => {
    const config = uiNodeToTreePanelConfig(outlinerBody(), () => {}, "outliner");
    const rendered = render(createElement(Fragment, null, config.emptyState));
    expect(rendered.container.textContent).toContain("Seed Left");
    expect(sectionState(rendered.container)).toBe("open");
    fireEvent.click(rendered.container.querySelector('[data-slot="tree-section-row"]') as Element);
    expect(sectionState(rendered.container)).toBe("closed");
  });
});
//#endregion 🌲️PanelBody
