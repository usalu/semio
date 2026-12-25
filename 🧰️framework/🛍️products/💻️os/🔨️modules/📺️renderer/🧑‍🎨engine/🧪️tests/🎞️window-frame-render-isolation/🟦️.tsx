/** 🎞️ Per-frame state of one window must not re-render a sibling window: a 30 fps stream of node updates in window A commits A only (re-render storm class: per-frame state belongs in window transient, not in shared host state). */
import { Profiler, createElement, useMemo, useReducer, useState } from "react";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { type Anchor, ANCHORS, Footer, type NavbarItem, type PanelTabNode } from "@semio-tech/ui-react";
import { cleanup, render, act } from "@semio-tech/ui-react/test";
import { afterEach, describe, expect, it } from "vitest";
import { initialShellState, InterpretedUiNode, type ShellAction, shellReducer, UiDocumentStore } from "../../🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx";
import { usePanelSelectionPropsV1 } from "../../🧱️elements/🏛️ShellHost/📋️panel-hosting/🗂️panel-selection/🟦️.ts";
import { timeTravelPeerPresenceV1 } from "../../🧱️elements/🛠️ShellHelpers/⏪️time-travel/🟦️.tsx";
import chrome from "./🔣️.json";
import { buildContractSnapshot, noopAction } from "../🧰️engine-contract-helpers/🟦️.ts";

const textSnapshot = (key: string, value: string, revision: number) => ({
  ...buildContractSnapshot({ key, component: { type: "text", value, emphasize: null, dataAttributes: null } as never }),
  revision,
});

const mountWindow = (store: UiDocumentStore, counts: Map<string, number>, id: string) => createElement(Profiler, { id, onRender: (profilerId: string) => { counts.set(profilerId, (counts.get(profilerId) ?? 0) + 1); } },
  createElement(InterpretedUiNode, { store, onAction: noopAction, onIntent: noopAction, requestContextMenu: undefined }));

afterEach(() => cleanup());

describe("window frame render isolation", () => {
  it("commits only the ticking window across a 30-frame stream", () => {
    const frames = new UiDocumentStore("frames");
    const quiet = new UiDocumentStore("quiet");
    frames.loadSnapshot(textSnapshot("frames", "tick 0", 0));
    quiet.loadSnapshot(textSnapshot("quiet", "static", 0));
    const counts = new Map<string, number>();
    const view = render(createElement("div", null, mountWindow(frames, counts, "frames"), mountWindow(quiet, counts, "quiet")));
    const mounted = { frames: counts.get("frames") ?? 0, quiet: counts.get("quiet") ?? 0 };
    expect(mounted.frames).toBeGreaterThan(0);
    expect(mounted.quiet).toBeGreaterThan(0);
    for (let frame = 1; frame <= 30; frame += 1) act(() => frames.loadSnapshot(textSnapshot("frames", `tick ${frame}`, frame)));
    expect(view.container.textContent).toContain("tick 30");
    expect(view.container.textContent).toContain("static");
    expect(counts.get("quiet")).toBe(mounted.quiet);
    expect(counts.get("frames")! - mounted.frames).toBeLessThanOrEqual(30);
    expect(counts.get("frames")! - mounted.frames).toBeGreaterThan(0);
  });

  it("an identical re-load of a window snapshot keeps every node reference and commits nothing", () => {
    const store = new UiDocumentStore("same");
    store.loadSnapshot(textSnapshot("same", "x", 0));
    const before = store.getState().nodes.get(0);
    const counts = new Map<string, number>();
    render(mountWindow(store, counts, "same"));
    const mounted = counts.get("same") ?? 0;
    for (let n = 0; n < 10; n += 1) act(() => store.loadSnapshot(textSnapshot("same", "x", 0)));
    expect(store.getState().nodes.get(0)).toBe(before);
    expect(counts.get("same")).toBe(mounted);
    act(() => store.loadSnapshot(textSnapshot("same", "y", 1)));
    expect(counts.get("same")).toBeGreaterThan(mounted);
  });
});

type ShellDrive = { dispatch: (action: ShellAction) => void; setHistoryRows: (rows: number) => void };

const NO_PEERS: Parameters<typeof timeTravelPeerPresenceV1>[0] = [];
const NO_TABS = Object.fromEntries(ANCHORS.map((anchor) => [anchor, []])) as unknown as Record<Anchor, readonly PanelTabNode[]>;

function ChromeHarness({ drive, footer, pressed }: { readonly drive: ShellDrive; readonly footer: { renders: number }; readonly pressed: (toolId: string | null) => void }) {
  const [state, dispatch] = useReducer(shellReducer, undefined, () => initialShellState({ locale: "en", plugins: [], storage: createMemoryStoragePort() }));
  const [historyRows, setHistoryRows] = useState(0);
  Object.assign(drive, { dispatch, setHistoryRows });
  const activePaths = useMemo(() => Object.fromEntries(ANCHORS.map((anchor) => [anchor, state.layout.panels[anchor].path])) as unknown as Record<Anchor, readonly string[]>, [state.layout.panels]);
  const selection = usePanelSelectionPropsV1(
    { anchors: NO_TABS, panels: state.layout.panels, activePaths, pathMemory: state.layout.panelPathMemory },
    { onVisibleChange: () => pressed(state.actionPane.activeToolId), onActiveTabPathChange: () => {}, onPathMemoryChange: () => {}, drillOnOpen: (path) => path },
  );
  const entries = useMemo(() => Array.from({ length: historyRows }, (_, seq) => ({ seq })) as unknown as Parameters<typeof timeTravelPeerPresenceV1>[1], [historyRows]);
  const presence = useMemo(() => timeTravelPeerPresenceV1(NO_PEERS, entries, { terminology: "", locale: "en" }), [entries]);
  const items = useMemo(() => {
    const tabs = selection(chrome.anchor as Anchor);
    const list: NavbarItem[] = [{ key: "tabs", content: createElement("button", { type: "button", "data-probe": "", onClick: () => tabs.onVisibleChange?.(true) }, String(presence.peers.length)) }];
    return Object.assign(list, { filter: (predicate: (item: NavbarItem) => boolean) => { footer.renders += 0.5; return Array.prototype.filter.call(list, predicate) as NavbarItem[]; } });
  }, [selection, presence.peers]);
  return createElement(Footer, { items });
}

describe("shell chrome render isolation", () => {
  it(chrome.law, () => {
    const drive = {} as ShellDrive;
    const footer = { renders: 0 };
    let seen: string | null = null;
    const view = render(createElement(ChromeHarness, { drive, footer, pressed: (toolId) => { seen = toolId; } }));
    expect(footer.renders).toBeGreaterThan(0);
    const counted = chrome.steps.map((step) => {
      const before = footer.renders;
      act(() => {
        for (const action of step.dispatch) drive.dispatch(action as unknown as ShellAction);
        if (step.historyRows !== undefined) drive.setHistoryRows(step.historyRows);
      });
      return { name: step.name, footerRenders: footer.renders - before };
    });
    expect(counted).toEqual(chrome.steps.map(({ name, footerRenders }) => ({ name, footerRenders })));
    const rendered = footer.renders;
    act(() => drive.dispatch({ type: "SET_ACTIVE_TOOL", toolId: chrome.pressSees }));
    expect(footer.renders).toBe(rendered);
    act(() => view.container.querySelector<HTMLButtonElement>("[data-probe]")!.click());
    expect(seen).toBe(chrome.pressSees);
  });
});
