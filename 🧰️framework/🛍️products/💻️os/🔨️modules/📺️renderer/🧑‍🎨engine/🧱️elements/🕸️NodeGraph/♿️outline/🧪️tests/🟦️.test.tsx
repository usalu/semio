// @vitest-environment jsdom
/** 🧪️ The hidden outline against a shared scene, its names computed by dom-accessibility-api and the markup checked by axe-core. */

import * as React from "react";
import { cleanup, fireEvent, render, within } from "@testing-library/react";
import axe from "axe-core";
import { computeAccessibleName } from "dom-accessibility-api";
import { afterEach, describe, expect, it, vi } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import { GraphAccessibleOutline, graphOutline, outlineAnnouncement, outlineResult, resultText, type GraphOutline, type GraphOutlineLabels, type GraphNodeState } from "../🟦️.tsx";

const labels: GraphOutlineLabels = {
  nodes: "Node list", wires: "Connection list", problems: "Problems", input: "input", output: "output", open: "not connected", value: "value", result: "result", items: "items", more: "more", previous: "Previous entries", next: "Next entries", of: "of", all: "All ports and connections",
  kinds: { node: "node", inputSlider: "slider", neuron: "operator" },
  states: { ok: "ready", queued: "waiting", computing: "computing", error: "error", blocked: "blocked", skipped: "not computed", disabled: "disabled" },
};

afterEach(cleanup);

describe("node graph accessible outline", () => {
  it("derives nodes, ports and wires from the scene", () => expect(graphOutline(fixture.scene)).toEqual(fixture.outline));

  it("names every node, leads a problem to its node and passes axe", async () => {
    const focus = vi.fn();
    const { container } = render(<GraphAccessibleOutline scene={fixture.scene} labels={labels} onFocusNode={focus} />);
    expect([...container.querySelectorAll("[data-graph-outline-node] > button")].map((button) => computeAccessibleName(button))).toEqual(fixture.accessibleNames);
    const problem = container.querySelector("[data-graph-problems] button")!;
    fireEvent.click(problem);
    expect(focus).toHaveBeenCalledWith(fixture.problemFocus);
    expect((await axe.run(container, { rules: { "color-contrast": { enabled: false }, region: { enabled: false } } })).violations).toEqual([]);
  });

  it("summarises computed values with their type and unit", () => {
    for (const row of fixture.results) expect(resultText(outlineResult(row.port, row.value), labels)).toBe(row.expected);
  });

  it("states a cancelled node as not computed", () => {
    const scene = { ...fixture.scene, capabilitiesJson: JSON.stringify({ evaluation: { halted: true } }), statusJson: JSON.stringify({ m: { status: "queued" } }) };
    expect(graphOutline(scene).nodes.map((node) => [node.state, node.results.length])).toEqual([["ok", 1], ["skipped", 0]]);
  });

  it("states a disabled node and offers to turn it on again, and its reader off", () => {
    const onEdit = vi.fn();
    const scene = { ...fixture.scene, hostSnapshotJson: JSON.stringify({ widgets: [{ id: "n", kind: "neuron", neuronKind: "math.add", params: { $disabled: true } }, { id: "m", kind: "neuron", neuronKind: "math.add" }] }), statusJson: JSON.stringify({ n: { status: "disabled" }, m: { status: "disabled" } }) };
    expect(graphOutline(scene).nodes.map((node) => [node.state, node.off, node.results.length, node.message])).toEqual([["disabled", true, 0, null], ["disabled", false, 0, null]]);
    const actions = { labels: { duplicate: "Duplicate", group: "Group", ungroup: "Ungroup", rename: "Rename", openCluster: "Open", openDefinition: "Definition", disable: "Disable", enable: "Enable" }, editable: true, onOpen: () => {}, onRename: () => {}, onEdit };
    const { getByRole } = render(<GraphAccessibleOutline scene={scene} labels={labels} actions={actions} onFocusNode={() => {}} />);
    for (const name of ["Enable: Radius", "Disable: Double"]) fireEvent.click(getByRole("button", { name }));
    expect(onEdit.mock.calls.map(([operations]) => operations[0])).toEqual([{ operation: "setNodeParam", nodeId: "n", key: "disabled", value: "false" }, { operation: "setNodeParam", nodeId: "m", key: "disabled", value: "true" }]);
  });

  it("routes unchanged rows to the latest owner after rerender", () => {
    const firstFocus = vi.fn(), nextFocus = vi.fn(), firstEdit = vi.fn(), nextEdit = vi.fn();
    const actions = { labels: { duplicate: "Duplicate", group: "Group", ungroup: "Ungroup", rename: "Rename", openCluster: "Open", openDefinition: "Definition", disable: "Disable", enable: "Enable" }, editable: true, onOpen: () => {}, onRename: () => {}, onEdit: firstEdit };
    const { getByRole, rerender } = render(<GraphAccessibleOutline scene={fixture.scene} labels={labels} actions={actions} onFocusNode={firstFocus} />);
    rerender(<GraphAccessibleOutline scene={fixture.scene} labels={labels} actions={{ ...actions, onEdit: nextEdit }} onFocusNode={nextFocus} />);
    fireEvent.click(getByRole("button", { name: fixture.accessibleNames[0] }));
    fireEvent.click(getByRole("button", { name: "Duplicate: Radius" }));
    expect(firstFocus).not.toHaveBeenCalled();
    expect(firstEdit).not.toHaveBeenCalled();
    expect(nextFocus).toHaveBeenCalledWith("n");
    expect(nextEdit).toHaveBeenCalledWith([{ operation: "duplicate", nodeIds: ["n"] }]);
  });

  it("keeps callback owners separate across mounted graphs", () => {
    const first = vi.fn(), replacement = vi.fn(), other = vi.fn();
    const view = (focus: typeof first) => <><section aria-label="first graph"><GraphAccessibleOutline scene={fixture.scene} labels={labels} onFocusNode={focus} /></section><section aria-label="second graph"><GraphAccessibleOutline scene={fixture.scene} labels={labels} onFocusNode={other} /></section></>;
    const { getByRole, rerender } = render(view(first));
    rerender(view(replacement));
    const one = getByRole("region", { name: "first graph" });
    const two = getByRole("region", { name: "second graph" });
    fireEvent.click(within(one).getByRole("button", { name: fixture.accessibleNames[0] }));
    fireEvent.click(within(two).getByRole("button", { name: fixture.accessibleNames[0] }));
    expect(first).not.toHaveBeenCalled();
    expect(replacement).toHaveBeenCalledExactlyOnceWith("n");
    expect(other).toHaveBeenCalledExactlyOnceWith("n");
  });

  it("announces only settled changes, in one short batch", () => {
    for (const row of fixture.announcements) {
      const outline: GraphOutline = { wires: [], nodes: (row.nodes as [string, string, GraphNodeState, string | null, string | null][]).map(([id, name, state, sum, message]) => ({ id, name, kind: "neuron", operator: null, value: null, results: sum === null ? [] : [{ port: "sum", shown: [sum], items: null, type: null }], state, message, selected: false, ports: [] })) };
      expect(outlineAnnouncement(new Map(Object.entries(row.said as Record<string, string>)), outline, labels)).toBe(row.expected);
    }
  });

  it("offers the editing actions beside each node and for a selection", () => {
    const onEdit = vi.fn(), onOpen = vi.fn(), onRename = vi.fn();
    const scene = { nodes: [{ id: "c", label: "Sum", x: 0, y: 0, width: 1, height: 1, inputs: [], outputs: [] }, { id: "n", label: "Add", x: 0, y: 0, width: 1, height: 1, inputs: [], outputs: [] }], edges: [], selection: ["c", "n"], hostSnapshotJson: JSON.stringify({ widgets: [{ id: "c", kind: "cluster" }, { id: "n", kind: "neuron" }] }) };
    const actions = { labels: { duplicate: "Duplicate", group: "Group", ungroup: "Ungroup", rename: "Rename", openCluster: "Open", openDefinition: "Definition", disable: "Disable", enable: "Enable" }, editable: true, onOpen, onRename, onEdit };
    const { getByRole, queryByRole, rerender } = render(<GraphAccessibleOutline scene={scene} labels={labels} actions={actions} onFocusNode={() => {}} />);
    for (const name of ["Group", "Open: Sum", "Rename: Sum", "Ungroup: Sum", "Duplicate: Add"]) fireEvent.click(getByRole("button", { name }));
    expect(onEdit.mock.calls.map(([operations]) => operations[0])).toEqual([{ operation: "makeCluster", nodeIds: ["c", "n"], name: "" }, { operation: "dissolveCluster", nodeId: "c" }, { operation: "duplicate", nodeIds: ["n"] }]);
    expect([onOpen.mock.calls, onRename.mock.calls]).toEqual([[["c"]], [["c"]]]);
    expect(queryByRole("button", { name: "Ungroup: Add" })).toBeNull();
    rerender(<GraphAccessibleOutline scene={scene} labels={labels} actions={{ ...actions, editable: false }} onFocusNode={() => {}} />);
    expect([queryByRole("button", { name: "Open: Sum" }) !== null, queryByRole("button", { name: "Duplicate: Add" }), queryByRole("button", { name: "Group" })]).toEqual([true, null, null]);
  });
});
