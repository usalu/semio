/** 🌳️ The canvas outline reads the retained scene lane, maps its keys, pages without selecting and is a multi select listbox to a role query. */
import selectMode from "./select-mode.json";
import typeahead from "./typeahead.json";
import focusRetirement from "./focus-retirement.json";
import pages from "./paging-publication.json";
import surfaceRows from "../../../../🧪️tests/🎞️editor-feedback/surface-rows.json";
import { cleanup, fireEvent, render, screen } from "@semio-tech/ui-react/test";
import { act, createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import fixture from "../../../../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🌳️outline/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { SelectionOutlineV1, canvasOutlineStepV1, selectionOutlineV1, selectionOutlinePageActionV1 } from "../../🌳️outline/🟦️.tsx";

const outline = { label: "Layers", hint: "", domainId: "strokes", granularity: "stroke", total: 3, offset: 0, before: null, after: null, page: { domainId: "options", granularity: "option", keep: ["unit:mm"], anchor: "b", step: 50 }, ...fixture.expected.en };
const selectionOutlineJson = JSON.stringify(outline);

describe("canvas outline", () => {
  afterEach(cleanup);

  it.each(focusRetirement)("restores focus after $transition from $start", ({ start, transition, focus, leaves }) => {
    const surface = document.createElement("button");
    const elsewhere = document.createElement("button");
    document.body.append(surface, elsewhere);
    const onLeave = vi.fn(() => surface.focus());
    const renderOutline = (value: typeof outline | null) => createElement(SelectionOutlineV1, { outline: value, onAction: vi.fn(), onLeave });
    const view = render(renderOutline(outline));
    try {
      const listbox = screen.getByRole("listbox", { name: "Layers" });
      const button = screen.getByRole("button", { name: "Layers" });
      const starts = { listbox, button, elsewhere };
      act(() => starts[start as keyof typeof starts].focus());
      if (transition === "unmount") view.unmount();
      else if (transition === "updated") view.rerender(renderOutline({ ...outline, summary: "Changed" }));
      else view.rerender(renderOutline(transition === "empty" ? { ...outline, total: 0, rows: [] } : null));
      const targets = { surface, elsewhere, body: document.body, listbox };
      expect(document.activeElement).toBe(targets[focus as keyof typeof targets]);
      expect(onLeave).toHaveBeenCalledTimes(leaves);
    } finally {
      view.unmount();
      surface.remove();
      elsewhere.remove();
    }
  });

  it("reads only a retained outline document", () => {
    expect(selectionOutlineV1(selectionOutlineJson)).toEqual(outline);
    expect(selectionOutlineV1(JSON.stringify([{ role: "meta", outline }]))).toBeNull();
  });

  it("maps each key of the fixture", () => {
    for (const step of fixture.steps) expect(canvasOutlineStepV1(outline, step.from, step.key, false), step.key).toMatchObject({ activeId: step.activeId, select: step.select, leave: step.leave });
    for (const key of fixture.ignored) expect(canvasOutlineStepV1(outline, "a", key, false)).toBeNull();
  });

  it("pages beyond the shown window without selecting", () => {
    expect(canvasOutlineStepV1({ ...outline, total: 101, after: "d" }, "c", "ArrowDown", false)).toMatchObject({ activeId: "d", select: null, page: 50 });
    expect(canvasOutlineStepV1({ ...outline, total: 101, after: "d" }, "c", "PageUp", false)).toMatchObject({ activeId: "c", select: null, page: null, handled: true });
    expect(canvasOutlineStepV1({ ...outline, total: 101, offset: 98, before: "previous" }, "c", "PageDown", false)).toMatchObject({ activeId: "c", select: null, page: null, handled: true });
    expect(selectionOutlinePageActionV1(outline, 50)).toEqual({
      action: "interactionSelect",
      args: { domainId: "options", targets: JSON.stringify([{ granularity: "option", id: "unit:mm" }, { granularity: "option", id: "outline:50:b" }]), merge: "replace", method: "pick" },
    });
  });

  it("is a multi select listbox to an accessibility query", () => {
    const onAction = vi.fn();
    render(createElement(SelectionOutlineV1, { outline: selectionOutlineV1(selectionOutlineJson), onAction, onLeave: vi.fn() }));
    const list = screen.getByRole("listbox", { name: "Layers" });
    expect(list.getAttribute("aria-multiselectable")).toBe("true");
    expect(screen.getAllByRole("option").map((option) => option.getAttribute("aria-selected"))).toEqual(["false", "true", "false"]);
    expect(screen.getByRole("status").textContent).toBe(fixture.expected.en.summary);
    fireEvent.keyDown(list, { key: "ArrowDown" });
    fireEvent.keyDown(list, { key: " " });
    expect(onAction).toHaveBeenCalledWith("interactionSelect", { domainId: "strokes", targets: JSON.stringify([{ granularity: "stroke", id: "c" }]), merge: "invertive", method: "pick" });
  });

  it("finds outline labels without dispatching a selection", () => {
    const onAction = vi.fn();
    const searchOutline = { ...outline, total: typeahead.rows.length, rows: typeahead.rows };
    render(createElement(SelectionOutlineV1, { outline: searchOutline, onAction, onLeave: vi.fn() }));
    const list = screen.getByRole("listbox", { name: "Layers" });
    fireEvent.click(screen.getByRole("button", { name: "Layers" }));
    for (const { key, ms, active, handled, ...modifiers } of typeahead.keys) {
      const event = new KeyboardEvent("keydown", { key, ...modifiers, bubbles: true, cancelable: true });
      Object.defineProperty(event, "timeStamp", { value: ms });
      act(() => { list.dispatchEvent(event); });
      const activeId = list.getAttribute("aria-activedescendant");
      expect(activeId && document.getElementById(activeId)?.getAttribute("data-outline-target"), key).toBe(active);
      expect(event.defaultPrevented, key).toBe(handled);
    }
    expect(onAction).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(list);
  });

  it("holds the outline cursor and gates input until a requested page settles", async () => {
    const paged = { ...outline, total: 101, after: "d", page: { ...outline.page, earlier: "Earlier", later: "Later" } };
    let reply: { finish(): void; reject(): void } | undefined;
    const onAction = vi.fn((action: string, _args: unknown) => action === "interactionSelect" && reply === undefined
      ? new Promise<void>((resolve, fail) => { reply = { finish: resolve, reject: () => fail(new Error("Page unavailable")) }; })
      : undefined);
    const props = { outline: paged, onAction, onLeave: vi.fn() };
    const view = render(createElement(SelectionOutlineV1, props));
    fireEvent.click(screen.getByRole("button", { name: "Layers" }));
    const list = screen.getByRole("listbox", { name: "Layers" });
    fireEvent.keyDown(list, { key: "End" });
    const first = list.getAttribute("aria-activedescendant");
    fireEvent.keyDown(list, { key: "PageDown" });
    expect(list.getAttribute("aria-busy")).toBe("true");
    expect(list.getAttribute("aria-activedescendant")).toBe(first);
    fireEvent.keyDown(list, { key: "PageDown" });
    fireEvent.keyDown(list, { key: " " });
    expect(onAction).toHaveBeenCalledTimes(1);
    await act(async () => { reply!.reject(); });
    expect(list.getAttribute("aria-busy")).toBeNull();
    expect(list.getAttribute("aria-activedescendant")).toBe(first);

    reply = undefined;
    fireEvent.keyDown(list, { key: "PageDown" });
    const next = { ...paged, offset: 50, before: "c", after: "f", rows: [{ id: "d", label: "Door", selected: false }, { id: "e", label: "Edge", selected: true }] };
    view.rerender(createElement(SelectionOutlineV1, { ...props, outline: next }));
    await act(async () => { reply!.finish(); });
    const activeId = list.getAttribute("aria-activedescendant");
    expect(activeId && document.getElementById(activeId)?.getAttribute("data-outline-target")).toBe("d");
    expect(document.activeElement).toBe(list);
    expect(list.getAttribute("aria-busy")).toBeNull();
    fireEvent.keyDown(list, { key: " " });
    const args = onAction.mock.calls.at(-1)?.[1];
    expect(args).toMatchObject({ targets: JSON.stringify([{ granularity: "stroke", id: "d" }]), merge: "invertive" });
  });


  it.each(pages.cases)("coordinates paging with the rendered outline: $name", async row => {
    vi.useFakeTimers();
    try {
      const replies: (() => void)[] = [];
      const onAction = vi.fn(() => new Promise<void>(resolve => replies.push(resolve)));
      const onLeave = vi.fn();
      const first = { ...outline, total: 130, after: "d", page: { ...outline.page, earlier: "Earlier", later: "Later" } };
      const next = { ...first, offset: 50, before: "c", after: "f", rows: [{ id:"d",label:"Door",selected:false },{ id:"e",label:"Edge",selected:true }] };
      const element = (value: typeof first) => createElement(SelectionOutlineV1,{ outline:value,onAction,onLeave });
      const view = render(element(first));
      fireEvent.click(screen.getByRole("button",{name:"Layers"}));
      const list = screen.getByRole("listbox",{name:"Layers"});
      const press = () => fireEvent.keyDown(list,{key:"PageDown"});
      press();
      for (const [index,step] of row.steps.entries()) {
        if (step === "press") press();
        if (step === "accept" || step === "acceptFirst") await act(async () => replies[0]!());
        if (step === "publish") view.rerender(element(next));
        if (step === "replace") view.rerender(element({...first,domainId:"other-document",page:{...first.page,anchor:"new-view"}}));
        if (step === "escape") fireEvent.keyDown(list,{key:"Escape"});
        if (step === "expire") act(() => vi.advanceTimersByTime(pages.publicationGraceMs));
        expect(onAction.mock.calls.length,step).toBe(row.calls[index]!);
        expect(list.getAttribute("aria-busy") === "true",step).toBe(row.busy[index]!);
      }
    } finally { cleanup(); vi.useRealTimers(); }
  });

  it("opens from its pager trigger and closes when focus leaves", () => {
    const paged = { ...outline, total: 101, after: "d", page: { ...outline.page, earlier: "Earlier", later: "Later" } };
    const onAction = vi.fn();
    const view = render(createElement(SelectionOutlineV1, { outline: paged, onAction, onLeave: vi.fn() }));
    const trigger = screen.getByRole("button", { name: "Layers" });
    const panel = view.container.querySelector("[data-canvas-outline]")!;
    trigger.focus();
    expect(panel.className).not.toContain("flex-col");
    fireEvent.click(trigger);
    const list = screen.getByRole("listbox", { name: "Layers" });
    expect(document.activeElement).toBe(list);
    expect(panel.className).toContain("flex-col");
    expect(panel.hasAttribute("data-shared-border-frame")).toBe(true);
    expect(list.getAttribute("data-orientation")).toBe(surfaceRows.outline.axis);
    const pages = surfaceRows.outline.pages.map(name => screen.getByRole("button", { name }));
    expect(pages.map(button => button.textContent)).toEqual(surfaceRows.outline.pages);
    expect(pages.every(button => button.hasAttribute("data-shared-border-cell"))).toBe(true);
    expect(pages[0]?.parentElement?.hasAttribute("data-shared-border-cells")).toBe(true);
    fireEvent.click(pages[1]!);
    const { action, args } = selectionOutlinePageActionV1(paged, surfaceRows.outline.offset);
    expect(onAction).toHaveBeenCalledWith(action, args);
    expect(document.activeElement).toBe(list);
    fireEvent.blur(list, { relatedTarget: document.body });
    expect(panel.className).not.toContain("flex-col");
  });

  it("offers a touch multi-selection mode without changing ordinary picks", () => {
    const paged = { ...outline, rows: outline.rows.map(row => ({ ...row, selected: false })), total: 101, after: "d", page: { ...outline.page, earlier: "Earlier", later: "Later" } };
    const onAction = vi.fn();
    render(createElement(SelectionOutlineV1, { outline: paged, onAction, onLeave: vi.fn() }));
    fireEvent.click(screen.getByRole("button", { name: "Layers" }));
    const toggle = screen.getByRole("button", { name: /Select multiple/ });
    expect(toggle.getAttribute("aria-pressed")).toBe("false");
    fireEvent.click(toggle);
    expect(toggle.getAttribute("aria-pressed")).toBe("true");
    const options = screen.getAllByRole("option");
    fireEvent.click(options[0]!); fireEvent.click(options[1]!);
    expect(onAction.mock.calls.map(([, args]) => [JSON.parse(args.targets)[0].id, args.merge])).toEqual([["a", "invertive"], ["b", "invertive"]]);
    fireEvent.click(toggle); fireEvent.click(options[2]!);
    expect(onAction.mock.calls.at(-1)![1].merge).toBe("replace");
  });

  it("opens a one-page outline and allows touch-style multiple selection", () => {
    const single = { ...outline, rows: outline.rows.map(row => ({ ...row, selected: false })) };
    const onAction = vi.fn();
    render(createElement(SelectionOutlineV1, { outline: single, onAction, onLeave: vi.fn() }));
    fireEvent.click(screen.getByRole("button", { name: "Layers" }));
    const list = screen.getByRole("listbox", { name: "Layers" });
    expect(document.activeElement).toBe(list);
    expect(screen.queryByRole("button", { name: "Earlier" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Later" })).toBeNull();
    const toggle = screen.getByRole("button", { name: "Select multiple" });
    expect(toggle.getAttribute("aria-pressed")).toBe("false");
    fireEvent.click(toggle);
    expect(toggle.getAttribute("aria-pressed")).toBe("true");
    const options = screen.getAllByRole("option");
    toggle.focus();
    fireEvent.pointerDown(options[0]!, { pointerType: "touch" });
    expect(document.activeElement).toBe(list);
    fireEvent.click(options[0]!); fireEvent.click(options[1]!);
    fireEvent.click(toggle); fireEvent.click(options[2]!);
    expect(onAction.mock.calls.map(([, args]) => ({ id: JSON.parse(args.targets)[0].id, merge: args.merge }))).toEqual(selectMode.activations);
  });

  it("does not reopen a pending context menu after the list loses focus", () => {
    const onAction = vi.fn();
    const view = render(createElement(SelectionOutlineV1, { outline, onAction, onLeave: vi.fn() }));
    const list = screen.getByRole("listbox", { name: "Layers" });
    list.focus();
    fireEvent.keyDown(list, { key: "Home" });
    fireEvent.keyDown(list, { key: "ContextMenu" });
    expect(onAction).toHaveBeenCalledOnce();
    const reopened = vi.fn();
    list.addEventListener("keydown", reopened);
    fireEvent.blur(list, { relatedTarget: document.body });
    const selected = { ...outline, rows: outline.rows.map(row => ({ ...row, selected: row.id === "a" })) };
    view.rerender(createElement(SelectionOutlineV1, { outline: selected, onAction, onLeave: vi.fn() }));
    expect(reopened).not.toHaveBeenCalled();
  });
});
