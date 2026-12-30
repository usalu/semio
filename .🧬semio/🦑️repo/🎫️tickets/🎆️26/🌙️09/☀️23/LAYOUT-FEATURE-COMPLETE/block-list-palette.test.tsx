import test from "node:test";
import assert from "node:assert/strict";
import { JSDOM } from "jsdom";
import * as React from "react";
import fixture from "./block-list-palette-fixture.json" with { type: "json" };

test("the extracted BlockList palette keeps group order, button actions, and the copy drag protocol", async () => {
  const { window } = new JSDOM("<!doctype html><body></body>", { url: "https://example.test" });
  const globals = ["window", "document", "navigator", "Node", "HTMLElement", "MutationObserver", "IS_REACT_ACT_ENVIRONMENT"] as const;
  const previous = globals.map(name => [name, Object.getOwnPropertyDescriptor(globalThis, name)] as const);
  for (const name of globals) Object.defineProperty(globalThis, name, { configurable: true, writable: true, value: name === "window" ? window : name === "IS_REACT_ACT_ENVIRONMENT" ? true : window[name] });
  const { render, fireEvent, cleanup } = await import("@testing-library/react/pure");
  const { activeUiDriver, UiDriverProvider } = await import("@semio-tech/ui-react");
  const { BlockPalette, PALETTE_DRAG_MIME } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🗃️palette/🟦️.tsx");
  try {
    const added = [];
    const panel = targetStepId => <UiDriverProvider driver={{ ...activeUiDriver(), drag: "surface" }}><BlockPalette palette={fixture.entries} targetStepId={targetStepId} onAdd={(...args) => added.push(args)} /></UiDriverProvider>;
    const view = render(panel(fixture.target));
    const buttons = () => [...view.container.querySelectorAll("button[data-block-kind]")];
    assert.deepEqual(buttons().map(button => button.getAttribute("aria-label")), fixture.order);
    assert.deepEqual([...view.container.querySelectorAll('[role="group"]')].map(group => window.document.getElementById(group.getAttribute("aria-labelledby")).textContent), fixture.groups);
    assert.equal(buttons()[2].closest('[role="group"]'), null);
    fireEvent.click(buttons()[1]);
    fireEvent.keyDown(buttons()[2], { key: "Enter" });
    fireEvent.keyDown(buttons()[3], { key: " " });
    assert.deepEqual(added, fixture.adds);

    const data = new Map();
    const dataTransfer = { setData: (type, value) => data.set(type, value), effectAllowed: "" };
    assert.equal(buttons()[0].parentElement.draggable, true);
    fireEvent.dragStart(buttons()[0].parentElement, { dataTransfer });
    assert.equal(PALETTE_DRAG_MIME, fixture.drag.mime);
    assert.equal(data.get(fixture.drag.mime), fixture.drag.kind);
    assert.equal(dataTransfer.effectAllowed, fixture.drag.effect);

    view.rerender(panel(undefined));
    assert.ok(buttons().every(button => button.disabled && !button.parentElement.draggable));
    fireEvent.click(buttons()[0]);
    assert.deepEqual(added, fixture.adds);
  } finally {
    cleanup();
    for (const [name, descriptor] of previous) if (descriptor) Object.defineProperty(globalThis, name, descriptor); else Reflect.deleteProperty(globalThis, name);
    window.close();
  }
});

