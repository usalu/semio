// @vitest-environment jsdom
/** 🧪️ The open path of one surface: in by a cluster, back by the path bar, one camera per level, every edit of a level naming its path. */

import * as React from "react";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import owners from "../../../🛠️ShellHelpers/📍️surface-point/🧪️tests/owners.json";
import fixture from "../🧫️fixtures/🔣️.json";
import { ClusterPathBar, useClusterLevels, type ClusterLevels } from "../🧭️path-bar/🟦️.tsx";

const viewport = { x: 5, y: 5, zoom: 2 };
const scene = { nodes: [], edges: [], editable: true, viewport, hostSnapshotJson: JSON.stringify(fixture.hostSnapshot) };
const labels = { path: "Cluster path", root: "Document", readOnly: "Read only", addInput: "Add input", addOutput: "Add output", item: "Item", previousItem: "Previous item", nextItem: "Next item", round: "Round", previousRound: "Previous round", nextRound: "Next round", loading: "Loading values", cancel: "Cancel", ports: "Ports", inputs: "Inputs", outputs: "Outputs", portName: "Name", list: "List", moveUp: "Up", moveDown: "Down", remove: "Remove" };

afterEach(cleanup);

describe("cluster levels of a surface", () => {
  it("fits each open cluster to its own viewport when sibling shells reuse a surface ID", () => {
    const panes: ClusterLevels[] = [];
    function Graph({ index }: { index: number }) {
      const host = React.useRef<HTMLDivElement>(null);
      panes[index] = useClusterLevels({ ...scene, selection: ["cluster_1::sum"] }, fixture.operators, () => {}, "graph", owners.surfaceId, host);
      return <div ref={host} data-surface-id={owners.surfaceId} />;
    }
    const view = render(<><Graph index={0} /><Graph index={1} /></>);
    const hosts = view.container.querySelectorAll<HTMLElement>("[data-surface-id]");
    owners.views.forEach(({ width, height }, index) => {
      hosts[index]!.getBoundingClientRect = () => new DOMRect(0, 0, width, height);
    });
    React.act(() => panes.forEach(pane => pane.open("cluster_1")));
    React.act(() => panes.forEach(pane => pane.onAction({ controllerId: "graph", action: "focusSelection" })));
    expect(panes.map(pane => pane.scene?.viewport?.zoom)).toEqual(owners.views.map(row => row.zoom));
  });

  it("opens a cluster, keeps its camera and leads back to the document's own", () => {
    const sent: unknown[] = [];
    let levels!: ClusterLevels;
    const Surface = () => {
      levels = useClusterLevels(scene, fixture.operators, (action) => sent.push(action));
      return <ClusterPathBar levels={levels} editable labels={labels} />;
    };
    const view = render(<Surface />);
    expect(view.queryByRole("navigation")).toBeNull();
    React.act(() => levels.open("cluster_1"));
    expect([levels.scene!.editable, view.getByRole("button", { name: "Scale" }).getAttribute("aria-current")]).toEqual([true, "page"]);
    const moved = { x: 30, y: 40, zoom: 0.5 };
    React.act(() => levels.onAction({ controllerId: "c", action: "nodeGraphViewport", args: { viewport: moved } }));
    for (const row of fixture.actions) React.act(() => levels.onAction({ controllerId: "c", ...row.surface }));
    expect(sent).toEqual([{ controllerId: "", action: "setClusterView", args: { surfaceId: "", view: { path: ["cluster_1"], picks: [{ item: 0, round: 0 }] } } }, ...fixture.actions.map((row) => ({ controllerId: "c", ...row.document }))]);
    fireEvent.click(view.getByRole("button", { name: "Document" }));
    expect([levels.scene!.viewport, view.queryByRole("navigation")]).toEqual([viewport, null]);
    React.act(() => levels.open("cluster_1"));
    expect(levels.scene!.viewport).toEqual(moved);
  });

  it("asks for the chosen item and round, shows that it waits and can cancel", () => {
    const page = { item: 0, items: 3, round: 0, rounds: 2, more: true, ready: 1, done: 1, total: 1, loading: false, halted: false };
    const rows = { "cluster_1/factor": { out: { value: 1 }, error: "no" }, "cluster_1/inner/deep": {}, "cluster_1/@": page };
    const evaluated = { ...scene, evalJson: JSON.stringify({ version: 1, channels: rows, source: {}, generation: "0" }) };
    const sent: { args?: unknown }[] = [];
    const record = (action: { args?: unknown }) => sent.push(action);
    let levels!: ClusterLevels;
    const Surface = () => {
      levels = useClusterLevels(evaluated, fixture.operators, record);
      return <ClusterPathBar levels={levels} editable labels={labels} />;
    };
    const view = render(<Surface />);
    React.act(() => levels.open("cluster_1"));
    expect([JSON.parse(levels.scene!.evalJson!), JSON.parse(levels.scene!.statusJson!)]).toEqual([{ factor: rows["cluster_1/factor"] }, { factor: { status: "error", message: "no" } }]);
    expect([view.queryByText("Loading values"), view.getByText("Item 1/3").tagName, view.getByText("Round 1/2+").tagName]).toEqual([null, "OUTPUT", "OUTPUT"]);
    fireEvent.click(view.getByRole("button", { name: "Next item" }));
    expect(sent.at(-1)!.args).toEqual({ surfaceId: "", view: { path: ["cluster_1"], picks: [{ item: 1, round: 0 }] } });
    expect(view.getByText("Loading values")).toBeTruthy();
    fireEvent.click(view.getByRole("button", { name: "Cancel" }));
    expect(sent.at(-1)).toEqual({ controllerId: "", action: "flowEvalCancel", args: { surfaceId: "" } });
    React.act(() => levels.showPick({ item: 0, round: 0, count: 4 }));
    expect(sent.at(-1)!.args).toEqual({ surfaceId: "", view: { path: ["cluster_1"], picks: [{ item: 0, round: 0 }], count: 4 } });
  });
});

describe("cluster port controls", () => {
  it.each(fixture.portKeys)("handles $key composing=$composing", ({ key, composing, changes }) => {
    const sent: unknown[] = [];
    const levels = {
      crumbs: [{ id: "c", name: "Scale" }], show: () => {}, pick: { item: 0, round: 0 }, page: null, showPick: () => {}, cancel: () => {},
      ports: { inputs: ["a", "b"].map((id) => ({ id, name: id, list: false })), outputs: [] }, changePort: (change: unknown) => sent.push(change),
    };
    const view = render(<ClusterPathBar levels={levels} editable labels={labels} />);
    const trigger = view.getByRole("button", { name: labels.ports });
    fireEvent.click(trigger);
    const field = view.getByRole("textbox", { name: "Name: a" });
    fireEvent.change(field, { target: { value: "Sum" } });
    fireEvent.keyDown(field, { key, altKey: key === "ArrowDown", isComposing: composing });
    if (key === "Enter" && !composing) {
      view.rerender(<ClusterPathBar levels={levels} editable labels={labels} />);
      fireEvent.blur(field);
    }
    expect(sent).toEqual(changes);
    fireEvent.keyDown(trigger, { key: "Escape" });
    expect(trigger.getAttribute("aria-expanded")).toBe("false");
    expect(document.activeElement).toBe(trigger);
  });
});
