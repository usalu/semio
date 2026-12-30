import { expect, test } from "bun:test";
import { getByRole, fireEvent, within } from "@testing-library/dom";
import { blockListPresentationFixture as fixture } from "@semio-tech/ui/testing/fixtures";
import { createElement, act } from "react";
import { createRoot } from "react-dom/client";
import { JSDOM } from "jsdom";
import { BlockPalette, PALETTE_DRAG_MIME } from "../🟦️.tsx";

test("the authored palette preserves groups and step authority for keyboard, pointer and drag", async () => {
  const dom = new JSDOM("<main></main>");
  const previous = { window: globalThis.window, document: globalThis.document };
  Object.assign(globalThis, { window: dom.window, document: dom.window.document, IS_REACT_ACT_ENVIRONMENT: true });
  const body = dom.window.document.querySelector("main")!;
  const root = createRoot(body);
  const added: [string, string][] = [];
  const render = (targetStepId: string | undefined) => root.render(createElement(BlockPalette, {
    palette: fixture.groupedPalette.entries, targetStepId, onAdd: (step, kind) => added.push([step, kind]),
  }));
  try {
    await act(() => render("schedule"));
    for (const group of fixture.groupedPalette.groups) {
      const owned = within(getByRole(body, "group", { name: group.heading }));
      expect(owned.getAllByRole("button").map(button => button.getAttribute("aria-label"))).toEqual(group.labels);
    }
    const filter = getByRole(body, "button", { name: "Filter" }) as HTMLButtonElement;
    await act(() => fireEvent.click(filter));
    expect(added).toEqual([["schedule", "filter"]]);
    const transfer = { effectAllowed: "none", setData: (type: string, value: string) => drops.set(type, value) };
    const drops = new Map<string, string>();
    fireEvent.dragStart(filter, { dataTransfer: transfer });
    expect(drops.get(PALETTE_DRAG_MIME)).toBe("filter");
    expect(transfer.effectAllowed).toBe("copy");

    await act(() => render(undefined));
    expect(filter.disabled).toBe(true);
    fireEvent.click(filter);
    expect(added).toHaveLength(1);
    expect(filter.draggable).toBe(false);
  } finally {
    await act(() => root.unmount());
    Object.assign(globalThis, previous, { IS_REACT_ACT_ENVIRONMENT: false });
    dom.window.close();
  }
});
