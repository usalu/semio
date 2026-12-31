import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { UiDocumentStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx";
import { UiNodeView } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx";
import fixture from "./opaque-copy-controls.json";

afterEach(cleanup);

it.each(fixture.cases)("exposes the $language loss notice and distinct copy actions", ({ warning, glb, gltf }) => {
  const accessibility = { label: null, description: null, live: "off", shortcut: null, hidden: false };
  const style = { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" };
  const node = (id: number, key: string, component: Record<string, unknown>, children: number[] = []) => ({
    id, key, component, children, accessibility, style, activity: "idle", disabled: false, transition: null, bindings: [], menu: null,
    layout: { kind: "leaf", width: "hug", height: "hug" },
  });
  const stack = (id: number, key: string, children: number[], axis: "horizontal" | "vertical") => ({
    ...node(id, key, { type: "container", role: "plain", label: null, description: null }, children),
    layout: { kind: "stack", axis, gap: "none", padding: { all: "none" }, align: "stretch", justify: "start", grow: axis === "vertical", wrap: axis === "horizontal" },
  });
  const button = (id: number, format: "glb" | "gltf", label: string) => ({
    ...node(id, `gltf-opaque-copy-${format}`, { type: "button", label, icon: "" }),
    accessibility: { ...accessibility, label },
    bindings: [{ trigger: "activate", action: fixture.action, args: { format }, capability: null }],
  });
  const surface = "gltf:opaque";
  const store = new UiDocumentStore(surface);
  const nodes = [
    stack(0, "gltf-opaque-document", [1, 2, 5], "vertical"),
    { ...node(1, "gltf-opaque-copy-warning", { type: "text", value: warning, emphasize: true }), accessibility: { ...accessibility, live: "polite" }, style: { ...style, tone: "warning" } },
    stack(2, "gltf-opaque-copy-actions", [3, 4], "horizontal"),
    button(3, "glb", glb),
    button(4, "gltf", gltf),
    node(5, "world", { type: "text", value: "Viewport" }),
  ];
  store.loadSnapshot({ surface, root: 0, revision: 1, nodes } as Parameters<UiDocumentStore["loadSnapshot"]>[0]);
  const onIntent = vi.fn();
  const view = render(<UiNodeView store={store} id={0} context={{ store, onAction: () => {}, onIntent }} />);

  expect(view.getByText(warning).getAttribute("aria-live")).toBe("polite");
  const frame = view.container.querySelector<HTMLElement>('[data-ui-node-key="gltf-opaque-document"]');
  expect(frame?.style.flexDirection).toBe("column");
  expect(view.getByText("Viewport")).toBeDefined();
  fireEvent.click(view.getByRole("button", { name: glb }));
  fireEvent.click(view.getByRole("button", { name: gltf }));
  expect(onIntent.mock.calls.map(([intent]) => ({ action: intent.action, args: intent.args }))).toEqual([
    { action: fixture.action, args: { format: "glb" } },
    { action: fixture.action, args: { format: "gltf" } },
  ]);
});
