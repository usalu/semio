import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { arrayMove } from "@dnd-kit/sortable";
import { bisectLeft, bisectRight } from "d3-array";
import jsonPatch, { type Operation } from "fast-json-patch";
import { afterEach, describe, expect, it, vi } from "vitest";
import { DEFAULT_UI_DRIVER, UiDriverProvider, uiI18n } from "@semio-tech/ui-react";
import { blockListInteractionFixture as fixture } from "@semio-tech/ui/testing/fixtures";
import { blockListWindowSlicesV1 } from "@semio-tech/framework";
import { BlockListHost } from "../../🧱️elements/🧩️BlockListHost/🟦️.tsx";
import { blockListAutoScrollV1, blockListDropTargetV1, blockListKeyIntentV1, blockListMoveEventsV1, blockListMoveTargetV1, blockListOrderV1, blockListPickV1, blockListSpaceV1, blockListWindowV1, type BlockListEventV1 } from "../../🧱️elements/🧩️BlockListHost/🧭️model/🟦️.ts";

const steps = fixture.steps.map((step) => ({ ...step, blocks: step.blocks.map((block) => ({ ...block, target: { granularity: "field", id: block.id } })) }));
const ids = blockListOrderV1(steps);
type Layout = { readonly id: string; blocks: string[] }[];
const layout = (): Layout => steps.map((step) => ({ id: step.id, blocks: step.blocks.map((block) => block.id) }));

/** 🔮️ Applies the host events with independent JSON Patch operations. */
function applied(events: readonly BlockListEventV1[]): string[][] {
  let document = layout();
  const patch = (operation: Operation): void => {
    document = jsonPatch.applyPatch(document, [operation], true, false).newDocument;
  };
  const pathOf = (id: string): string => {
    const step = document.findIndex((entry) => entry.blocks.includes(id));
    return `/${step}/blocks/${document[step]!.blocks.indexOf(id)}`;
  };
  for (const event of events) {
    const args = event.args as { blockId?: string; blockIds?: string[]; toStepId: string; index: number };
    const to = document.findIndex((step) => step.id === args.toStepId);
    if (!args.blockIds) {
      patch({ op: "move", from: pathOf(args.blockId!), path: `/${to}/blocks/${args.index}` });
      continue;
    }
    for (const id of args.blockIds) patch({ op: "remove", path: pathOf(id) });
    args.blockIds.forEach((id, offset) => patch({ op: "add", path: `/${to}/blocks/${args.index + offset}`, value: id }));
  }
  return document.map((step) => step.blocks);
}

describe("BlockList rules", () => {
  it("moves blocks up, down and across steps, batched or one by one, as JSON Patch agrees", () => {
    for (const move of fixture.moves) {
      const place = blockListMoveTargetV1(steps, move.ids, move.direction as never);
      expect([move.name, place ?? null]).toEqual([move.name, move.target]);
      for (const batch of [true, false]) expect([move.name, batch, applied(place ? blockListMoveEventsV1(steps, move.ids, place, batch) : [])]).toEqual([move.name, batch, move.layout]);
    }
    expect(applied(blockListMoveEventsV1(steps, ["a"], { toStepId: "one", index: 2 }, false))[0]).toEqual(arrayMove(["a", "b", "c"], 0, 2));
  });

  it("replaces, toggles and ranges the selection", () => {
    for (const pick of fixture.picks) {
      const result = blockListPickV1(pick.selected, pick.anchor, ids, pick.id, pick.modifiers);
      expect([pick.name, [...result.selected].sort(), result.anchor, result.merge, result.targets]).toEqual([pick.name, pick.expected, pick.anchorAfter, pick.merge, pick.targets]);
    }
  });

  it("names every keyboard intent", () => {
    for (const row of fixture.keys) expect([row.key, row.modifiers, blockListKeyIntentV1({ key: row.key, ...row.modifiers }) ?? null]).toEqual([row.key, row.modifiers, row.intent]);
  });

  it("finds the insertion place and line under the pointer", () => {
    for (const drop of fixture.drops) expect([drop.name, blockListDropTargetV1(steps, fixture.dropItems as never, drop.ids, drop.y)]).toEqual([drop.name, { stepId: drop.stepId, index: drop.index, line: drop.line }]);
  });

  it("scrolls only near an edge", () => {
    for (const row of fixture.autoScroll) {
      const delta = blockListAutoScrollV1(row.y, row.top, row.bottom);
      expect(delta === 0 ? "none" : delta < 0 ? "up" : "down").toBe(row.expected);
    }
  });

  it("renders the same row window as an independent bisection", () => {
    for (const row of fixture.windows) {
      expect([row.name, blockListWindowV1(blockListSpaceV1(row.count, row.height, []), row.scrollTop, row.viewport, row.overscan)]).toEqual([row.name, { start: row.start, end: row.end }]);
      const starts = Array.from({ length: row.count }, (_, index) => index * row.height);
      expect(row.start).toBe(Math.max(0, bisectRight(starts, row.scrollTop) - 1 - row.overscan));
      expect(row.end).toBe(Math.min(row.count, bisectLeft(starts, row.scrollTop + row.viewport) + row.overscan));
    }
  });
});

const COMMANDS = ["renameBlock", "renameStep", "removeBlocks", "moveBlocks", "duplicateBlocks", "duplicateStep", "copyBlocks", "cutBlocks", "pasteBlocks", "addBlockAt"];

function mount(extra: Record<string, unknown> = {}, requestContextMenu?: () => Promise<{ id: string; label: string; action: string }[]>) {
  const onAction = vi.fn();
  const node = (scene: Record<string, unknown>) => ({ surfaceId: "design", controllerId: "forms", blockList: { steps, palette: [{ blockKind: "text", label: "Text", iconId: "type" }], domainId: "fields", commands: COMMANDS, ...scene } });
  const element = (scene: Record<string, unknown>) => <UiDriverProvider driver={DEFAULT_UI_DRIVER}><BlockListHost requestContextMenu={requestContextMenu} node={node(scene) as never} onAction={onAction} /></UiDriverProvider>;
  const view = render(element(extra));
  const title = (id: string) => view.container.querySelector<HTMLElement>(`[data-bl-focus="block:${id}"]`)!;
  const press = (id: string, key: string, modifiers: Record<string, boolean> = {}) => {
    act(() => title(id).focus());
    fireEvent.keyDown(title(id), { key, ...modifiers });
  };
  const events = () => onAction.mock.calls.map(([call]) => [call.action, call.args]).filter(([action]) => action !== "interactionSelect");
  const announced = () => view.container.querySelector("[data-bl-announcement]")!.textContent;
  return { view, onAction, title, press, events, announced, update: (scene: Record<string, unknown>) => view.rerender(element(scene)) };
}

/** 🖱️ jsdom has no `PointerEvent`; the drag reads the button, position and pointer identity. */
class TestPointerEvent extends MouseEvent {
  readonly pointerId: number;
  readonly pointerType: string;
  constructor(type: string, init: PointerEventInit) {
    super(type, init);
    this.pointerId = init.pointerId ?? 0;
    this.pointerType = init.pointerType ?? "";
  }
}
window.PointerEvent ??= TestPointerEvent as typeof PointerEvent;

afterEach(async () => {
  cleanup();
  await uiI18n.changeLanguage("en");
});

describe("BlockList host", () => {
  it("renames inline with one event on Enter and none on Escape", () => {
    const host = mount();
    host.press("b", "F2");
    const input = screen.getByRole("textbox", { name: "Rename: B" }) as HTMLInputElement;
    expect(input.value).toBe("B");
    fireEvent.change(input, { target: { value: "  Better  " } });
    fireEvent.keyDown(input, { key: "Enter" });
    expect(host.events()).toEqual([["renameBlock", { stepId: "one", blockId: "b", title: "Better" }]]);
    expect(document.activeElement).toBe(host.title("b"));
    host.press("b", "Enter");
    fireEvent.change(screen.getByRole("textbox", { name: "Rename: B" }), { target: { value: "Dropped" } });
    fireEvent.keyDown(screen.getByRole("textbox", { name: "Rename: B" }), { key: "Escape" });
    expect(screen.queryByRole("textbox")).toBeNull();
    expect(host.events()).toHaveLength(1);
  });

  it("offers no rename, duplicate or clipboard events a plugin does not map", () => {
    const host = mount({ commands: undefined });
    for (const [key, modifiers] of [["F2", {}], ["d", { metaKey: true }], ["c", { ctrlKey: true }], ["v", { ctrlKey: true }]] as const) host.press("b", key, modifiers);
    expect(screen.queryByRole("textbox")).toBeNull();
    expect(host.events()).toEqual([]);
    host.press("b", "Delete");
    expect(host.events()).toEqual([["removeBlock", { stepId: "one", blockId: "b" }]]);
  });

  it("keeps a row menu when a previous background request returns", async () => {
    const waiting = Promise.withResolvers<{ id: string; label: string; action: string }[]>();
    const request = vi.fn(() => waiting.promise);
    const host = mount({ commands: ["clipboard"] }, request);
    host.title("b").focus();
    fireEvent.contextMenu(host.view.container.querySelector("[data-block-list-scroll]")!);
    expect(request).toHaveBeenCalledOnce();
    host.press("b", "F10", { shiftKey: true });
    expect(screen.getByRole("menuitem", { name: "Copy" })).toBeTruthy();
    await act(async () => waiting.resolve([{ id: "late", label: "Late", action: "late" }]));
    expect(screen.queryByText("Late")).toBeNull();
    fireEvent.click(screen.getByRole("menuitem", { name: "Copy" }));
    expect(host.events()).toEqual([["copy", {}]]);
  });

  it("offers framework copy, cut and paste in the menu and leaves their keys to the shell", () => {
    const host = mount({ commands: ["clipboard"] });
    host.press("b", "c", { metaKey: true });
    expect(host.events()).toEqual([]);
    for (const name of ["Copy", "Cut", "Paste"]) {
      host.press("b", "F10", { shiftKey: true });
      fireEvent.click(screen.getByRole("menuitem", { name }));
    }
    expect(host.events()).toEqual([["copy", {}], ["cut", {}], ["paste", {}]]);
  });

  it("clears the framework selection too when Escape clears the list's", () => {
    const host = mount();
    fireEvent.click(host.title("b"));
    host.press("b", "Escape");
    expect(host.events()).toEqual([["clearSelection", {}]]);
    host.press("b", "Escape");
    expect(host.events()).toHaveLength(1);
  });

  it("names each block's kind as the palette does, apart from its title", () => {
    const host = mount({ palette: [{ blockKind: steps[0]!.blocks[0]!.kind, label: "Long Text", iconId: "type" }] });
    const title = host.title(steps[0]!.blocks[0]!.id);
    expect(title.querySelector("[data-bl-kind]")!.textContent).toBe("Long Text");
    expect(title.textContent).toBe(`${steps[0]!.blocks[0]!.label} Long Text`);
  });

  it("selects several with Cmd and Shift and acts on all of them at once", () => {
    const host = mount();
    fireEvent.click(host.title("b"));
    fireEvent.click(host.title("d"), { metaKey: true });
    expect([host.title("b"), host.title("c"), host.title("d")].map((button) => button.getAttribute("aria-pressed"))).toEqual(["true", "false", "true"]);
    expect(host.onAction.mock.calls.at(-1)![0].args).toEqual({ domainId: "fields", targets: JSON.stringify([{ granularity: "field", id: "d" }]), merge: "invertive", method: "pick" });
    expect(host.announced()).toBe("2 selected");
    host.press("d", "c", { metaKey: true });
    host.press("d", "x", { metaKey: true });
    host.press("d", "d", { metaKey: true });
    host.press("d", "v", { metaKey: true });
    host.press("d", "Delete");
    expect(host.events()).toEqual([
      ["copyBlocks", { blockIds: ["b", "d"] }],
      ["cutBlocks", { blockIds: ["b", "d"] }],
      ["duplicateBlocks", { blockIds: ["b", "d"] }],
      ["pasteBlocks", { stepId: "two", index: 1 }],
      ["removeBlocks", { blockIds: ["b", "d"] }],
    ]);
    fireEvent.click(host.title("a"));
    fireEvent.click(host.title("c"), { shiftKey: true });
    expect(JSON.parse(host.onAction.mock.calls.at(-1)![0].args.targets)).toEqual(["a", "b", "c"].map((id) => ({ granularity: "field", id })));
  });

  it("moves focus and blocks by keyboard and says where they went", () => {
    const host = mount();
    host.press("a", "ArrowDown");
    expect(document.activeElement).toBe(host.title("b"));
    expect(host.view.container.querySelectorAll('[data-bl-focus][tabindex="0"]')).toHaveLength(1);
    host.press("b", "ArrowDown", { altKey: true });
    expect(host.events()).toEqual([["moveBlock", { blockId: "b", fromStepId: "one", toStepId: "one", index: 2 }]]);
    expect(host.announced()).toBe("B moved to position 3 of 3 in ONE");
    host.press("e", "PageDown", { altKey: true });
    expect(host.events().at(-1)).toEqual(["moveBlock", { blockId: "e", fromStepId: "two", toStepId: "three", index: 0 }]);
  });

  it("draws the preview, the required mark and the condition badge, in German too", async () => {
    await uiI18n.changeLanguage("de");
    const rich = steps.map((step, index) => (index ? step : { ...step, blocks: [{ ...step.blocks[0]!, required: true, badges: [{ id: "condition", label: "Bedingt" }], preview: { control: "choice", options: ["Ja", "Nein"] } }] }));
    const host = mount({ steps: rich });
    const card = host.view.container.querySelector('[data-block-id="a"]')!;
    expect(card.textContent).toContain("Bedingt");
    expect(card.querySelector("[data-bl-required]")!.textContent).toContain("Pflichtfeld");
    expect(card.querySelector('[data-bl-preview="choice"]')!.textContent).toContain("Nein");
    expect(card.querySelector('[data-bl-preview="choice"]')!.querySelectorAll("input, button, select, textarea")).toHaveLength(0);
    expect(screen.getByRole("button", { name: "Weitere Aktionen: A" })).toBeTruthy();
  });

  it("shows an empty state whose action adds a step", async () => {
    const host = mount({ steps: [] });
    expect(host.view.container.textContent).toContain("Add a step to begin.");
    fireEvent.click(host.view.container.querySelector("[data-bl-empty] button")!);
    expect(host.events()).toEqual([["addStep", {}]]);
    await act(() => uiI18n.changeLanguage("de"));
    expect(host.view.container.textContent).toContain("Füge zuerst einen Schritt hinzu.");
  });

  it("renders a window of 2,000 blocks and keeps list positions", () => {
    const many = [{ id: "big", title: "Big", blocks: Array.from({ length: 2000 }, (_, index) => ({ id: `n${index}`, label: `N${index}`, kind: "text" })) }];
    const host = mount({ steps: many });
    const rendered = host.view.container.querySelectorAll("[data-block-id]");
    expect(rendered.length).toBeGreaterThan(5);
    expect(rendered.length).toBeLessThan(60);
    expect(rendered[0]!.closest("li")!.getAttribute("aria-setsize")).toBe("2000");
    host.press("n0", "End");
    expect(document.activeElement).toBe(host.title("n1999"));
    expect(document.activeElement!.closest("li")!.getAttribute("aria-posinset")).toBe("2000");
  });

  it("drags a block into another step with an insertion line", () => {
    const rects = vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (this: Element) {
      const rows = [...document.querySelectorAll("[data-bl-row]")];
      const index = rows.indexOf(this);
      const top = index < 0 ? 0 : index * 40;
      return { top, bottom: index < 0 ? 1000 : top + 40, left: 0, right: 200, width: 200, height: index < 0 ? 1000 : 40, x: 0, y: top, toJSON: () => ({}) } as DOMRect;
    });
    try {
      const host = mount();
      const handle = host.view.container.querySelector('[data-block-id="a"] [data-slot="drag-handle"]')!;
      fireEvent.pointerDown(handle, { button: 0, pointerId: 1, pointerType: "mouse", clientX: 10, clientY: 45 });
      fireEvent.pointerMove(window, { pointerId: 1, clientX: 10, clientY: 270 });
      expect(host.view.container.querySelector("[data-bl-insertion]")).not.toBeNull();
      fireEvent.pointerUp(window, { pointerId: 1, clientX: 10, clientY: 270 });
      expect(host.view.container.querySelector("[data-bl-insertion]")).toBeNull();
      expect(host.events()).toEqual([["moveBlock", { blockId: "a", fromStepId: "one", toStepId: "two", index: 2 }]]);
    } finally {
      rects.mockRestore();
    }
  });
});

/** 🪟️ A windowed scene as a plugin delivers it: every step header, but only the blocks of one row range. */
function windowedSteps(counts: readonly number[], first: number, count: number) {
  return blockListWindowSlicesV1(counts, first, count).map(([offset, length], step) => ({
    id: `s${step}`,
    title: `Step ${step}`,
    blockCount: counts[step]!,
    blockOffset: offset,
    blocks: Array.from({ length }, (_, index) => ({ id: `s${step}b${offset + index}`, label: `Block ${offset + index}`, kind: "text", target: { granularity: "field", id: `s${step}b${offset + index}` } })),
  }));
}

function mountWindowed(counts: readonly number[], extra: Record<string, unknown> = {}) {
  const host = mount({ steps: windowedSteps(counts, 0, 60), rowExtent: 64, selectedIds: [], selectedCount: 0, ...extra });
  const scroll = () => host.view.container.querySelector<HTMLElement>("[data-block-list-scroll]")!;
  const rendered = () => [...host.view.container.querySelectorAll("[data-block-id]")].map((element) => element.getAttribute("data-block-id"));
  const scrollTo = (top: number) => {
    Object.defineProperty(scroll(), "scrollTop", { configurable: true, writable: true, value: top });
    fireEvent.scroll(scroll());
  };
  const deliver = (first: number, count: number, scene: Record<string, unknown> = {}) => host.update({ steps: windowedSteps(counts, first, count), rowExtent: 64, selectedIds: [], selectedCount: 0, ...extra, ...scene });
  const answer = () => {
    const { first, count } = host.events().filter(([action]) => action === "showRows").at(-1)![1];
    deliver(first, count);
  };
  return { ...host, scroll, rendered, scrollTo, deliver, answer };
}

describe("BlockList windowed scenes", () => {
  it("costs the same to scroll and edit with a hundred blocks per step as with a hundred million", () => {
    const run = (blocks: number) => {
      const host = mountWindowed([blocks, blocks, blocks]);
      const before = host.rendered();
      expect(host.events()).toEqual([]);
      host.scrollTo(64 * 200);
      host.answer();
      const after = host.rendered();
      host.press(after[12]!, "Delete");
      const events = host.events();
      const nodes = host.view.container.querySelectorAll("*").length;
      host.view.unmount();
      return { before, after, events, nodes };
    };
    const small = run(1000);
    expect(small.after.length).toBeGreaterThan(10);
    expect(small.after.length).toBeLessThan(60);
    expect(small.events.map(([action]) => action)).toEqual(["showRows", "removeBlock"]);
    expect(run(100_000_000)).toEqual(small);
  });

  it("asks for the next range only when the scroll leaves the delivered rows", () => {
    const host = mountWindowed([2000]);
    host.scrollTo(64 * 2);
    expect(host.events()).toEqual([]);
    host.scrollTo(64 * 1000);
    host.scrollTo(64 * 1000 + 1);
    const asked = host.events();
    expect(asked).toHaveLength(1);
    const { first, count } = asked[0]![1];
    expect(first).toBeGreaterThan(900);
    expect(count).toBeLessThan(80);
    host.answer();
    expect(host.events()).toHaveLength(1);
    const card = host.view.container.querySelector(`[data-block-id="s0b${first + 19}"]`)!;
    expect(card.closest("li")!.getAttribute("aria-posinset")).toBe(String(first + 20));
    expect(card.closest("li")!.getAttribute("aria-setsize")).toBe("2000");
  });

  it("carries keyboard focus across the edge of the window", () => {
    const host = mountWindowed([2000]);
    host.press("s0b0", "End");
    expect(host.events().at(-1)![0]).toBe("showRows");
    host.answer();
    expect(document.activeElement).toBe(host.title("s0b1999"));
    host.scrollTo(0);
    host.answer();
    fireEvent.keyDown(document.activeElement === document.body ? host.scroll() : document.activeElement!, { key: "ArrowUp" });
    host.answer();
    expect(document.activeElement).toBe(host.title("s0b1998"));
  });

  it("leaves a selection that reaches beyond the window to the plugin", () => {
    const host = mountWindowed([2000]);
    fireEvent.click(host.title("s0b1"));
    host.scrollTo(64 * 1000);
    host.answer();
    const target = host.rendered()[10]!;
    const index = Number(target.slice(3));
    fireEvent.click(host.title(target), { shiftKey: true });
    expect(host.events().at(-1)).toEqual(["selectRange", { fromId: "s0b1", toId: target }]);
    const { first, count } = host.events().filter(([action]) => action === "showRows").at(-1)![1];
    host.deliver(first, count, { selectedIds: windowedSteps([2000], first, count)[0]!.blocks.map((block) => block.id).filter((id) => Number(id.slice(3)) <= index), selectedCount: index });
    expect(host.title(target).getAttribute("aria-pressed")).toBe("true");
    host.press(target, "c", { metaKey: true });
    host.press(target, "ArrowUp", { altKey: true });
    host.press(target, "Delete");
    expect(host.events().slice(-3)).toEqual([
      ["copyBlocks", { selection: true }],
      ["moveBlocks", { selection: true, direction: "up" }],
      ["removeBlocks", { selection: true }],
    ]);
    expect(host.announced()).toBe(`Removed: ${index}`);
    host.press(target, "a", { metaKey: true });
    expect(host.events().at(-1)).toEqual(["selectAllBlocks", {}]);
  });

  it("moves one block by its position in the whole step", () => {
    const host = mountWindowed([2000, 3]);
    host.scrollTo(64 * 1000);
    host.answer();
    const target = host.rendered()[10]!;
    const index = Number(target.slice(3));
    host.press(target, "ArrowDown", { altKey: true });
    expect(host.events().at(-1)).toEqual(["moveBlock", { blockId: target, fromStepId: "s0", toStepId: "s0", index: index + 1 }]);
    host.press(target, "PageDown", { altKey: true });
    expect(host.events().at(-1)).toEqual(["moveBlock", { blockId: target, fromStepId: "s0", toStepId: "s1", index: 0 }]);
  });
});
