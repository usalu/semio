// @vitest-environment jsdom
import * as React from "react";
import { render, screen, fireEvent, cleanup } from "@testing-library/react";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import type { NodeGraphScene } from "@semio-tech/framework";
import { renderToStaticMarkup } from "react-dom/server";
import { alg, Graph } from "graphlib";
import { afterEach, expect, it, vi } from "vitest";
import fixture from "./🔣️.json";
import { NodeGraphHost } from "../../🟦️.tsx";
import { connectionTargets } from "../🟦️.tsx";

vi.mock("@semio-tech/framework-os/modules/renderer/engine/elements/WasmSessionLoader", async importOriginal => ({
  ...await importOriginal<typeof import("@semio-tech/framework-os/modules/renderer/engine/elements/WasmSessionLoader")>(),
  createFlowSession: () => new Promise(() => {}),
}));

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});
const nodes = fixture.nodes.map((node, index) => ({ ...node, instanceId: node.id, x: index * 200, y: 0, width: 120, height: 80 }));

function graphHost(editable: boolean, engine: string, sceneNodes: NonNullable<NodeGraphScene["nodes"]> = nodes, onAction: React.ComponentProps<typeof NodeGraphHost>["onAction"] = () => {}, edges: typeof fixture.sinks.edges = []) {
  return <NodeGraphHost node={{ type: "componentScene", surfaceId: "test.graph", controllerId: "test", componentKind: "node-graph",
    nodeGraph: { nodes: sceneNodes, edges, editable, capabilitiesJson: JSON.stringify({ engine }), viewport: { x: 0, y: 0, zoom: 1 } },
  }} onAction={onAction} />;
}

it("offers the chooser only on editable Flow scenes", () => {
  const graph = (editable: boolean, engine: string) => renderToStaticMarkup(graphHost(editable, engine));
  expect(graph(true, "flow")).toContain('data-testid="flow-connect-open"');
  expect(graph(false, "flow")).not.toContain('data-testid="flow-connect-open"');
  expect(graph(true, "graph")).not.toContain('data-testid="flow-connect-open"');
});

it.each([["en", "Connect ports"], ["de", "Anschlüsse verbinden"]] as const)("names the chooser in %s", (locale, label) => {
  const instance = createShellI18nInstance(locale);
  try {
    const markup = renderToStaticMarkup(<UiI18nProvider instance={instance}>{graphHost(true, "flow")}</UiI18nProvider>);
    expect(markup).toContain(`>${label}</button>`);
  } finally {
    disposeShellI18nInstance(instance);
  }
});

it("chooses explicit ports, validates live changes, cancels and dispatches canonical ids", () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  const dispatch = vi.fn();
  const { rerender } = render(graphHost(true, "flow", nodes, dispatch));
  const open = screen.getByTestId("flow-connect-open");
  fireEvent.click(open);
  fireEvent.change(screen.getByTestId("flow-connect-source-node"), { target: { value: "a" } });
  fireEvent.change(screen.getByTestId("flow-connect-source-port"), { target: { value: "out" } });
  fireEvent.change(screen.getByTestId("flow-connect-target-node"), { target: { value: "b" } });
  expect(Array.from((screen.getByTestId("flow-connect-target-port") as HTMLSelectElement).options, option => option.value)).toEqual(["", "in"]);
  expect((screen.getByTestId("flow-connect-submit") as HTMLButtonElement).disabled).toBe(true);
  fireEvent.change(screen.getByTestId("flow-connect-target-port"), { target: { value: "in" } });
  rerender(graphHost(true, "flow", nodes.slice(0, 1), dispatch));
  expect((screen.getByTestId("flow-connect-submit") as HTMLButtonElement).disabled).toBe(true);
  rerender(graphHost(true, "flow", nodes, dispatch));
  expect((screen.getByTestId("flow-connect-submit") as HTMLButtonElement).disabled).toBe(true);
  fireEvent.change(screen.getByTestId("flow-connect-target-node"), { target: { value: "b" } });
  fireEvent.change(screen.getByTestId("flow-connect-target-port"), { target: { value: "in" } });
  fireEvent.click(screen.getByTestId("flow-connect-submit"));
  expect(dispatch).toHaveBeenCalledWith({ controllerId: "test", action: "nodeGraphEdit", args: { surfaceId: "test.graph", operations: [fixture.expected] } });
  expect(document.activeElement).toBe(open);
  fireEvent.click(open);
  fireEvent.keyDown(screen.getByTestId("flow-connect-source-node"), { key: "Escape" });
  expect(screen.queryByTestId("flow-connect-cancel")).toBeNull();
  expect(document.activeElement).toBe(open);
});

const sinks = fixture.sinks.nodes.map((node, index) => ({ ...node, instanceId: node.id, x: index * 200, y: 0, width: 120, height: 80 }));

it("offers only inputs that keep the graph acyclic, as graphlib confirms", () => {
  const targets = connectionTargets(sinks, fixture.sinks.edges, "a", "out");
  expect(targets.map(node => [node.id, node.inputs.map(port => port.id.split("@")[1])])).toEqual(fixture.sinks.targets);
  const acyclic = sinks.filter(node => node.inputs.length && node.id !== "a").filter(node => {
    const graph = new Graph();
    for (const edge of fixture.sinks.edges) graph.setEdge(edge.sourceNodeId, edge.targetNodeId);
    graph.setEdge("a", node.id);
    return alg.isAcyclic(graph);
  });
  expect(targets.map(node => node.id)).toEqual(acyclic.map(node => node.id));
});

it.each(["en", "de"] as const)("wires and unwires an unnamed Preview input by keyboard, announced in %s", locale => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  const instance = createShellI18nInstance(locale);
  const texts = fixture.sinks.texts[locale];
  const dispatch = vi.fn();
  const host = (edges: typeof fixture.sinks.edges) => <UiI18nProvider instance={instance}>{graphHost(true, "flow", sinks, dispatch, edges)}</UiI18nProvider>;
  const status = () => screen.getByTestId("flow-connect-status").textContent;
  try {
    const { rerender } = render(host(fixture.sinks.edges));
    fireEvent.click(screen.getByTestId("flow-connect-open"));
    fireEvent.change(screen.getByTestId("flow-connect-source-node"), { target: { value: "a" } });
    fireEvent.change(screen.getByTestId("flow-connect-source-port"), { target: { value: "out" } });
    fireEvent.change(screen.getByTestId("flow-connect-target-node"), { target: { value: "preview" } });
    expect(screen.getByRole("option", { name: texts.input })).toBeTruthy();
    fireEvent.change(screen.getByTestId("flow-connect-target-port"), { target: { value: "@" } });
    fireEvent.click(screen.getByTestId("flow-connect-submit"));
    expect(dispatch).toHaveBeenLastCalledWith({ controllerId: "test", action: "nodeGraphEdit", args: { surfaceId: "test.graph", operations: [fixture.sinks.connect] } });
    expect(status()).toBe("");
    const wired = [...fixture.sinks.edges, fixture.sinks.wire];
    rerender(host(wired));
    expect(status()).toBe(texts.connected);
    fireEvent.click(screen.getByTestId("flow-connect-open"));
    fireEvent.click(screen.getByRole("button", { name: texts.disconnect }));
    expect(dispatch).toHaveBeenLastCalledWith({ controllerId: "test", action: "nodeGraphEdit", args: { surfaceId: "test.graph", operations: [fixture.sinks.disconnect] } });
    expect(document.activeElement).toBe(screen.getByTestId("flow-connect-source-node"));
    rerender(host(fixture.sinks.edges));
    expect(status()).toBe(texts.disconnected);
    fireEvent.keyDown(screen.getByTestId("flow-connect-source-node"), { key: "Escape" });
    expect(status()).toBe(texts.cancelled);
  } finally {
    disposeShellI18nInstance(instance);
  }
});

it.each(fixture.dismiss)("keeps graph connection keys local composing=$composing", ({ composing, open }) => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  const dispatch = vi.fn();
  render(graphHost(true, "flow", nodes, dispatch));
  const trigger = screen.getByTestId("flow-connect-open");
  fireEvent.click(trigger);
  const field = screen.getByTestId("flow-connect-source-node");
  expect(field.closest("[data-graph-controls]")?.hasAttribute("data-shared-border-frame")).toBe(true);
  fireEvent.keyDown(field, { key: "Escape", isComposing: composing });
  expect(trigger.getAttribute("aria-expanded")).toBe(String(open));
  expect(document.activeElement).toBe(open ? field : trigger);
});

