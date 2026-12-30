import { afterEach, expect, test, vi } from "vitest";
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { catalogueTreeDragController, createShellScope, ShellScopeProvider, CATALOGUE_DRAG_MIME } from "@semio-tech/ui-react";
import { createRef } from "react";
import Ajv from "ajv";
import fixture from "./graph-native-drop.json";
import outline from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/♿️outline/🧫️fixtures/🔣️.json";
const loader = vi.hoisted(() => ({ load: vi.fn() }));
vi.mock("@semio-tech/framework-os/modules/renderer/engine/elements/WasmSessionLoader", () => ({ createGraphSession: loader.load }));
vi.mock("@semio-tech/framework/canvas/react-renderer", () => ({ WasmCanvas: () => null }));
import { WasmGraphSurface } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧭️wasm-graph-surface/🟦️.tsx";

afterEach(() => { cleanup(); vi.restoreAllMocks(); loader.load.mockReset(); });

for (const row of fixture.cases) test(row.name, async () => {
  const valid = new Ajv().compile({ type: "object", required: ["controllerId", "action", "args"], properties: { controllerId: { const: "app" }, action: { const: "nodeGraphEdit" }, args: { type: "object", required: ["operations"], properties: { operations: { type: "array", minItems: 1, maxItems: 1, items: { type: "object", required: ["operation", "kind", "neuronKind", "x", "y"], properties: { operation: { const: "insert" }, kind: { const: "space" }, neuronKind: { const: "room" }, x: { const: 0 }, y: { const: 0 } } } } } } } });
  const shell = createShellScope({ shellId: "a", storage: {} as never, initialLocale: "en" });
  const foreign = createShellScope({ shellId: "b", storage: {} as never, initialLocale: "en" });
  const source = catalogueTreeDragController();
  const onAction = vi.fn();
  loader.load.mockReturnValue(new Promise(() => {}));
  const scene = { ...outline.scene, capabilitiesJson: JSON.stringify({ editRows: { insert: true } }) };
  const view = render(<ShellScopeProvider scope={shell}><WasmGraphSurface scene={scene as never} language="en" surfaceId="graph" controllerId="app" editable onAction={onAction} keyboardPort={createRef()} /></ShellScopeProvider>);
  const canvas = view.container.querySelector('[data-gesture-surface="dag"]')!;
  const surface = canvas.parentElement!;
  vi.spyOn(surface, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 200, bottom: 100, width: 200, height: 100, toJSON: () => ({}) });
  const owner = row.source === "other-native" ? foreign.rootRef : shell.rootRef;
  if (row.source.endsWith("native")) source.onDragStart!({ owner, sourceItem: { dragData: { [CATALOGUE_DRAG_MIME]: fixture.payload } }, items: [], section: {} } as never);
  if (row.source === "same-pointer") source.pointerPaletteDrag!.begin(fixture.payload, [CATALOGUE_DRAG_MIME], 7, owner);
  try {
    const makeEvent = (type: string) => {
      const event = new MouseEvent(type, { bubbles: true, cancelable: true, clientX: 100, clientY: 50 });
      Object.defineProperty(event, "dataTransfer", { value: { getData: (type: string) => row.mime && type === CATALOGUE_DRAG_MIME ? fixture.payload : "" } });
      return event;
    };
    const over = makeEvent("dragover"), drop = makeEvent("drop");
    await act(async () => { surface.dispatchEvent(over); surface.dispatchEvent(drop); });
    expect(over.defaultPrevented).toBe(row.allowed);
    expect(drop.defaultPrevented).toBe(row.allowed);
    expect(onAction).toHaveBeenCalledTimes(row.allowed ? 1 : 0);
    if (row.allowed) expect(valid(onAction.mock.calls[0][0])).toBe(true);
  } finally { source.onDragEnd!({ items: [], sourceItem: {}, section: {} } as never); view.unmount(); }
});
