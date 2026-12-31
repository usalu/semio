import * as React from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { Tree } from "../🟦️.tsx";
import { GhostProvider, GhostRegionShell } from "../../👻️PanelGhost/🟦️.tsx";
import { COMPOSE_WINDOW_TEMPLATE_MIME, windowTemplatePaletteTreeDragController, beginWindowTemplateDrag, endWindowTemplateDrag, readActiveWindowTemplateDragSession } from "../../🎨️Canvas/🪟️template-drag/🟦️.ts";
import { TreeReorderDropPreview } from "../🧲️drag-drop/🟦️.tsx";
import { type TreeDataSection } from "../📋️data/🟦️.ts";
import { treeDropBand } from "../../../🔨️modules/🫳️pointer-drag/🟦️.tsx";

afterEach(() => {
  cleanup();
  document.body.replaceChildren();
  vi.restoreAllMocks();
  document.documentElement.removeAttribute("data-drag-active");
});

const row = new DOMRect(10, 100, 200, 24);

describe("🫳️ the preview of a tree drop is a rectangle inside the row", () => {
  const preview = (position: "before" | "after" | "inside") => {
    const target = document.body.appendChild(document.createElement("div"));
    target.id = "row";
    target.getBoundingClientRect = () => row;
    render(<TreeReorderDropPreview preview={{ targetId: "row", position }} />);
    return document.body.querySelector<HTMLElement>('[data-slot="tree-drop-preview"]')!;
  };
  const box = (element: HTMLElement) => [element.style.left, element.style.top, element.style.width, element.style.height];

  it.each(["before", "after", "inside"] as const)("takes exactly the band of the row for a drop %s it, as the active place", (position) => {
    const element = preview(position);
    const band = treeDropBand({ left: row.left, top: row.top, right: row.right, bottom: row.bottom }, position);
    expect(box(element)).toEqual([`${band.left}px`, `${band.top}px`, `${band.right - band.left}px`, `${band.bottom - band.top}px`]);
    expect(element.hasAttribute("data-drop-place")).toBe(true);
    expect(element.hasAttribute("data-drop-active")).toBe(true);
    expect(element.className).not.toMatch(/border|h-0\.5|bg-primary/);
  });
});

describe("🫳️ a dragged tree row", () => {
  const sections: TreeDataSection[] = [{ id: "s", label: "Section", defaultOpen: true, items: [{ id: "one", label: "One", draggable: true, dragData: { "application/x-test": "1" } }, { id: "two", label: "Two" }] }];
  const transfer = () => ({ setData: vi.fn(), setDragImage: vi.fn(), types: [] as string[], effectAllowed: "", dropEffect: "" });
  const rowOf = (container: HTMLElement, id: string) => container.querySelector<HTMLElement>(`[id="${id}"]`)!;

  it("delivers the authored drag payload once to the target row", () => {
    const onDropData = vi.fn();
    const handleDrop = vi.fn();
    const target = { id: "target", label: "Target", onDropData };
    const { container } = render(<Tree sections={[{ ...sections[0]!, items: [target] }]} dragAndDropController={{ handleDrop }} />);
    const data: Record<string, string> = { page: "2", "application/vnd.code.tree.item": '["source"]' };
    fireEvent.drop(rowOf(container, target.id), { dataTransfer: { types: Object.keys(data), getData: (key: string) => data[key] } });
    expect(onDropData.mock.calls).toEqual([[{ page: "2" }]]);
    expect(handleDrop).not.toHaveBeenCalled();
  });

  it("leaves its place hidden, travels as glass and shows every other row as a place; the end of the drag takes it all back", () => {
    const { container } = render(<Tree sections={sections} dragAndDropController={{ handleDrop: vi.fn() }} />);
    const dataTransfer = transfer();
    act(() => void fireEvent.dragStart(rowOf(container, "one"), { dataTransfer }));
    const ghost = document.body.querySelector<HTMLElement>("[data-drag-ghost]")!;
    expect(ghost.textContent).toBe("One");
    expect(ghost.getAttribute("data-level")).toBe("menu");
    expect(dataTransfer.setDragImage).toHaveBeenCalledTimes(1);
    expect(document.documentElement.hasAttribute("data-drag-active")).toBe(true);
    expect(rowOf(container, "one").hasAttribute("data-drag-hidden")).toBe(true);
    expect(rowOf(container, "one").className).not.toMatch(/opacity-40/);
    expect(rowOf(container, "one").hasAttribute("data-drop-place")).toBe(false);
    expect(rowOf(container, "two").hasAttribute("data-drop-place")).toBe(true);
    act(() => void fireEvent.dragEnd(rowOf(container, "one"), { dataTransfer }));
    expect(document.body.querySelector("[data-drag-ghost]")).toBeNull();
    expect(document.documentElement.hasAttribute("data-drag-active")).toBe(false);
    expect(rowOf(container, "one").hasAttribute("data-drag-hidden")).toBe(false);
    expect(rowOf(container, "two").hasAttribute("data-drop-place")).toBe(false);
  });

  it("starts a reorder from the row itself, with no handle pressed first", () => {
    const mime = "application/x-semio-tree-row-reorder";
    const handleDrop = vi.fn();
    const rows = ["first", "second"].map((id) => ({ id, label: id, draggable: true, dragData: { [mime]: JSON.stringify({ layerId: id }) } }));
    const { container, getByText } = render(<Tree sections={[{ ...sections[0]!, items: rows }]} dragAndDropController={{ rowReorderMime: mime, handleDrop }} />);
    const held = new Map<string, string>();
    const dataTransfer = { ...transfer(), types: [] as string[], setData: (kind: string, value: string) => { held.set(kind, value); dataTransfer.types.push(kind); }, getData: (kind: string) => held.get(kind) ?? "" };
    const source = getByText("first").closest<HTMLElement>('[draggable="true"]');
    expect(source).not.toBeNull();
    act(() => void fireEvent.dragStart(source!, { dataTransfer }));
    act(() => void fireEvent.drop(rowOf(container, "second"), { dataTransfer }));
    expect(handleDrop).toHaveBeenCalledTimes(1);
    expect(handleDrop.mock.calls[0]![0].data[mime]).toBe('{"layerId":"first"}');
    expect(handleDrop.mock.calls[0]![0].target.id).toBe("second");
  });
});

it("template drag ghosts only its owning tree and retires on drag end",()=>{
 const paletteOwner={},keyboardOwner={},outsideOwner={};
 const payload=JSON.stringify({windowKindId:"fixture"}),sections:TreeDataSection[]=[{id:"s",label:"Section",defaultOpen:true,items:[{id:"palette",label:"Palette",draggable:true,dragData:{[COMPOSE_WINDOW_TEMPLATE_MIME]:payload}}]}];
 const view=render(<><GhostProvider><GhostRegionShell clickThroughWhenGhost data-testid="one"><Tree sections={sections} dragAndDropController={windowTemplatePaletteTreeDragController(paletteOwner)} /></GhostRegionShell></GhostProvider><GhostProvider><GhostRegionShell data-testid="other" /></GhostProvider></>);
 const one=view.getByTestId("one"),other=view.getByTestId("other"),source=view.container.querySelector<HTMLElement>('[id="palette"]')!;
 act(()=>beginWindowTemplateDrag({payload:{windowKindId:"keyboard"},label:"Keyboard"},keyboardOwner));expect(readActiveWindowTemplateDragSession(keyboardOwner)?.label).toBe("Keyboard");expect(readActiveWindowTemplateDragSession(paletteOwner)).toBeNull();expect(one.hasAttribute("data-ghost")).toBe(false);act(()=>endWindowTemplateDrag(keyboardOwner));
 const dataTransfer={setData:vi.fn(),setDragImage:vi.fn(),types:[] as string[],effectAllowed:"",dropEffect:""};
 act(()=>void fireEvent.dragStart(source,{dataTransfer}));expect(one.getAttribute("data-ghost")).toBe("true");expect(one.style.pointerEvents).toBe("none");expect(other.hasAttribute("data-ghost")).toBe(false);expect(readActiveWindowTemplateDragSession(paletteOwner)?.payload.windowKindId).toBe("fixture");
 act(()=>void fireEvent.dragEnd(source,{dataTransfer}));expect(readActiveWindowTemplateDragSession(paletteOwner)).toBeNull();expect(one.hasAttribute("data-ghost")).toBe(false);expect(one.style.pointerEvents).not.toBe("none");
 vi.stubGlobal("PointerEvent",MouseEvent);
 act(()=>void fireEvent.pointerDown(source,{button:0,clientX:0,clientY:0}));
 act(()=>void fireEvent.pointerMove(window,{buttons:1,clientX:20,clientY:0}));
 expect(one.getAttribute("data-ghost")).toBe("true");expect(one.style.pointerEvents).toBe("none");expect(other.hasAttribute("data-ghost")).toBe(false);
 act(()=>void fireEvent.pointerCancel(window));expect(one.hasAttribute("data-ghost")).toBe(false);expect(one.style.pointerEvents).not.toBe("none");vi.unstubAllGlobals();
 const outside=render(<Tree sections={sections} dragAndDropController={windowTemplatePaletteTreeDragController(outsideOwner)} />);
 const external=outside.container.querySelector<HTMLElement>('[id="palette"]')!;
 act(()=>void fireEvent.dragStart(external,{dataTransfer}));expect(readActiveWindowTemplateDragSession(outsideOwner)?.payload.windowKindId).toBe("fixture");expect(readActiveWindowTemplateDragSession(paletteOwner)).toBeNull();expect(one.hasAttribute("data-ghost")).toBe(false);expect(other.hasAttribute("data-ghost")).toBe(false);
 act(()=>void fireEvent.dragEnd(external,{dataTransfer}));expect(readActiveWindowTemplateDragSession(outsideOwner)).toBeNull();expect(one.style.pointerEvents).not.toBe("none");
});
