// @vitest-environment jsdom
import * as React from "react";
import { render, screen, fireEvent, cleanup } from "@testing-library/react";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, expect, it, vi } from "vitest";
import fixture from "./🔣️.json";
import { NodeGraphHost } from "../../🟦️.tsx";

vi.mock("@semio-tech/framework-os/modules/renderer/engine/elements/WasmSessionLoader", async importOriginal => ({
  ...await importOriginal<typeof import("@semio-tech/framework-os/modules/renderer/engine/elements/WasmSessionLoader")>(),
  createFlowSession: () => new Promise(() => {}),
}));

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});
const nodes = fixture.nodes.map((node, index) => ({ ...node, instanceId: node.id, x: index * 200, y: 0, width: 120, height: 80 }));

function graphHost(editable: boolean, engine: string, sceneNodes = nodes, onAction: React.ComponentProps<typeof NodeGraphHost>["onAction"] = () => {}) {
  return <NodeGraphHost node={{ type: "componentScene", surfaceId: "test.graph", controllerId: "test", componentKind: "node-graph",
    nodeGraph: { nodes: sceneNodes, edges: [], editable, capabilitiesJson: JSON.stringify({ engine }), viewport: { x: 0, y: 0, zoom: 1 } },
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
  fireEvent.change(screen.getByTestId("flow-connect-target-port"), { target: { value: "text" } });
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
