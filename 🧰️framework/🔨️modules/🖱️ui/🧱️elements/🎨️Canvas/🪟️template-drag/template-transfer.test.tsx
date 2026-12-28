import { act, renderHook } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { createShellScope, ShellScopeProvider } from "../../🐚️ShellScope/🟦️.tsx";
import { createMemoryStoragePort } from "../../../🔨️modules/🗄️storage-port/🟦️.ts";
import { useModeTemplateDropAndPreview } from "../📥️mode-template-drop-and-contexts/🟦️.tsx";
import { COMPOSE_WINDOW_TEMPLATE_MIME, windowTemplatePaletteTreeDragController, readActiveWindowTemplateDragSession } from "./🟦️.ts";
import cases from "./template-transfer.json";

function mount(id: string) {
  const scope = createShellScope({ shellId: id, storage: createMemoryStoragePort(), initialLocale: "en" });
  const body = document.createElement("div");
  body.getBoundingClientRect = () => new DOMRect(0, 0, 500, 300);
  scope.rootRef.current = body;
  const drop = vi.fn();
  const preview = vi.fn();
  const clear = vi.fn();
  const mode = renderHook(() => useModeTemplateDropAndPreview({
    modeBodyRef: { current: body }, stackDropElementsRef: { current: new Map() },
    windowsById: new Map(), dragState: null, templateDrag: null, dropZone: null,
    layoutState: { kind: "stack", children: [], activeWindowId: "" },
    setTemplateDrag: preview, clearTemplateDragPreview: clear, refreshDropZone: vi.fn(), onTemplateDrop: drop,
  }), { wrapper: ({ children }) => <ShellScopeProvider scope={scope}>{children}</ShellScopeProvider> });
  return { owner: scope.rootRef, drop, preview, clear, mode };
}

test.each(cases)("$name", ({ events, drops, held }) => {
  const left = mount("left");
  const right = mount("right");
  const source = windowTemplatePaletteTreeDragController(right.owner);
  const encoded = JSON.stringify({ windowKindId: "plan" });
  const sourceItem = { id: "plan", label: "Plan", dragData: { [COMPOSE_WINDOW_TEMPLATE_MIME]: encoded } };
  const emit = (type: string, pointerId: number, x = 25) => window.dispatchEvent(new PointerEvent(type, { pointerId, clientX: x, clientY: 40 }));
  try {
    source.pointerPaletteDrag!.begin(encoded, [COMPOSE_WINDOW_TEMPLATE_MIME], 7);
    source.onDragStart!({ items: [sourceItem], sourceItem, section: { id: "windows", items: [sourceItem] } });
    act(() => {
      emit("pointermove", 7);
      for (const event of events) {
        if (event === "unmount") right.mode.unmount();
        else if (event === "sourceCancel") source.pointerPaletteDrag!.cancel();
        else if (event === "blur") window.dispatchEvent(new Event("blur"));
        else emit(event.toLowerCase().includes("cancel") ? "pointercancel" : "pointerup", event.startsWith("other") ? 8 : 7, event === "outside" ? 600 : 25);
      }
    });
    expect([left.drop.mock.calls.length, right.drop.mock.calls.length]).toEqual(drops);
    expect(!!readActiveWindowTemplateDragSession(right.owner)).toBe(held);
    expect(left.clear).not.toHaveBeenCalled();
    if (!events.includes("unmount")) expect(right.clear).toHaveBeenCalledTimes(held ? 0 : 1);
    expect(left.preview).not.toHaveBeenCalled();
    expect(right.preview).toHaveBeenCalledOnce();
  } finally {
    source.pointerPaletteDrag!.cancel();
    left.mode.unmount();
    right.mode.unmount();
  }
});
