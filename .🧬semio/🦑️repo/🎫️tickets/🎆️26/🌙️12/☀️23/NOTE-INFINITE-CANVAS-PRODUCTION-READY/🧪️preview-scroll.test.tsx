import { createElement } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import fixture from "./🔣️preview-scroll.json";
import { InkPreviewView } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧩️ink-preview/🟦️.tsx";
afterEach(() => { cleanup(); vi.restoreAllMocks(); });
for (const row of fixture.cases) it(row.id, () => {
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(row.height);
  vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(row.content);
  const inputs: unknown[] = []; let bubbled = 0;
  const node = { type: "box", key: "root", direction: "stack", children: [{ type: "box", key: "list", region: "todo", label: "To do", direction: "column", scroll: true, children: [{ type: "text", key: "text", paragraphs: [{ runs: [{ text: "Item" }] }] }] }] };
  const view = render(createElement("div", { onPointerDown: () => { bubbled++; } }, createElement(InkPreviewView, { node, context: { interactive: row.interactive, onInput: (...args: unknown[]) => inputs.push(args) } } as any)));
  const region = view.container.querySelector('[data-ink-region="todo"]') as HTMLElement;
  const layer = view.container.querySelector('[data-ink-layer]') as HTMLElement; expect(layer.style.pointerEvents).toBe("none"); expect((layer.firstElementChild as HTMLElement).style.pointerEvents).toBe("auto");
  expect(region.getAttribute("role") === "region").toBe(row.focus);
  if (row.focus) { expect(region.tabIndex).toBe(0); expect(region.getAttribute("aria-label")).toBeTruthy(); fireEvent.keyDown(region, { key: "ArrowDown" }); expect(region.scrollTop).toBe(40); fireEvent.pointerDown(region, { button: 0 }); expect(bubbled).toBe(0); }
  if (row.interactive) { expect(region.getAttribute("role")).toBe("group"); expect(region.tabIndex).toBe(0); }
  expect(inputs).toEqual([]);
});

it("author retains keyboard reordering inside the projected scroll container", () => {
  const inputs: unknown[] = [];
  const node = { type: "box", key: "root", region: "list", label: "List", direction: "column", scroll: true, children: ["a", "b"].map(key => ({ type: "box", key, region: key, label: key, direction: "column", children: [] })) };
  const view = render(createElement(InkPreviewView, { node, context: { interactive: true, onInput: (...args: unknown[]) => inputs.push(args) } } as any));
  fireEvent.keyDown(view.container.querySelector('[data-ink-region="a"]')!, { key: "ArrowDown", altKey: true });
  expect(inputs).toEqual([["a", { type: "move", toRegion: "list", index: 1 }]]);
});

it("read-only regionless poll options expose bounded scroll without activating decoration", () => {
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(40);
  vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(160);
  const inputs: unknown[] = []; let bubbled = 0;
  const node = { type: "box", key: "root", direction: "stack", children: [{ type: "box", key: "options", direction: "column", scroll: true, children: [{ type: "text", key: "option", paragraphs: [{ runs: [{ text: "Option" }] }] }] }, { type: "text", key: "decoration", paragraphs: [{ runs: [{ text: "Decoration" }] }] }] };
  const view = render(createElement("div", { onPointerDown: () => { bubbled++; } }, createElement(InkPreviewView, { node, context: { interactive: false, onInput: (...args: unknown[]) => inputs.push(args) } } as any)));
  const region = view.container.querySelector("[data-ink-preview-scroll]") as HTMLElement;
  expect(region).toBeTruthy(); expect(region.getAttribute("role")).toBe("region"); expect(region.getAttribute("aria-label")).toBe("Scroll content"); expect(region.tabIndex).toBe(0);
  fireEvent.keyDown(region, { key: "ArrowDown" }); expect(region.scrollTop).toBe(40); fireEvent.pointerDown(region, { button: 0 }); expect(bubbled).toBe(0);
  const layers = view.container.querySelectorAll<HTMLElement>("[data-ink-layer]"); expect((layers[0].firstElementChild as HTMLElement).style.pointerEvents).toBe("auto"); expect((layers[1].firstElementChild as HTMLElement).style.pointerEvents).toBe("none"); expect(inputs).toEqual([]);
});

it.each([{ interactive: false, height: 160, content: 40 }, { interactive: true, height: 40, content: 160 }])("regionless fitted viewer or author adds no scroll focus", row => {
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(row.height); vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(row.content);
  const node = { type: "box", key: "root", direction: "stack", children: [{ type: "box", key: "options", direction: "column", scroll: true, children: [] }] };
  const view = render(createElement(InkPreviewView, { node, context: { interactive: row.interactive, onInput: () => {} } } as any));
  expect(view.container.querySelector("[data-ink-preview-scroll]")).toBeNull();
  const layer = view.container.querySelector("[data-ink-layer]") as HTMLElement;
  if (!row.interactive) expect((layer.firstElementChild!.firstElementChild as HTMLElement).style.pointerEvents).toBe("none");
});

it("read-only Poll-shaped options scroll without dispatching their embedded controls", () => {
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(40); vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(160);
  const inputs: unknown[] = [];
  const node = { type: "box", key: "poll", direction: "column", children: [
    { type: "field", key: "question", region: "question", label: "Edit question", value: "Question", multiline: false, mono: false, size: 15 },
    { type: "box", key: "options", direction: "column", gap: 8, scroll: true, grow: 1, children: [{ type: "box", key: "option:1", direction: "column", children: [
      { type: "box", key: "row:1", direction: "row", children: [{ type: "field", key: "label:1", region: "label:1", label: "Edit option", value: "Option", multiline: false, mono: false, size: 13 }, { type: "button", key: "vote:1", region: "vote:1", label: "Vote for option", icon: "plus" }] },
      { type: "progress", key: "share:1", label: "Option: 0/0", value: 0 }
    ] }] },
    { type: "field", key: "new", region: "new", label: "New option", value: "", multiline: false, mono: false, size: 13 }
  ] };
  const view = render(createElement(InkPreviewView, { node, context: { interactive: false, onInput: (...args: unknown[]) => inputs.push(args) } } as any));
  const region = view.getByRole("region", { name: "Scroll content" }); fireEvent.keyDown(region, { key: "ArrowDown" }); expect(region.scrollTop).toBe(40);
  fireEvent.click(view.getByRole("button", { name: "Vote for option", hidden: true })); expect(inputs).toEqual([]);
});
