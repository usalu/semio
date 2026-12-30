import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { fireEvent, getByRole } from "@testing-library/dom";
import { createElement, act } from "react";
import { createRoot } from "react-dom/client";
import { createDocumentSwitchesV1, createOpeningStateV1 } from "../../🟦️.ts";
import { DocumentSwitchCoverV1 } from "../../🟦️.tsx";
import cases from "./cases.json" with { type: "json" };

test.each(cases)("$locale uses $action to cancel the current document choice", async ({ locale, cancel, status, action }) => {
  const dom = new JSDOM('<div data-shell-id="s"><button id="trigger">Example</button><main></main></div>');
  const previous = { window: globalThis.window, document: globalThis.document, HTMLElement: globalThis.HTMLElement, Node: globalThis.Node, Element: globalThis.Element };
  Object.assign(globalThis, { window: dom.window, document: dom.window.document, HTMLElement: dom.window.HTMLElement, Node: dom.window.Node, Element: dom.window.Element, IS_REACT_ACT_ENVIRONMENT: true });
  const doc = dom.window.document;
  const main = doc.querySelector("main")!;
  const trigger = doc.querySelector("button")!;
  const switches = createDocumentSwitchesV1(), opening = createOpeningStateV1();
  const root = createRoot(main);
  try {
    trigger.focus();
    await act(() => root.render(createElement(DocumentSwitchCoverV1, { locale, switches, opening })));
    expect(main.children.length).toBe(0);
    const [first, current] = await act(() => [switches.begin("First"), switches.begin("River")] as const);
    expect(first.signal.aborted).toBe(true);
    expect(getByRole(main, "status").textContent).toBe(status);
    const button = getByRole(main, "button", { name: cancel });
    expect(doc.activeElement === button).toBe(true);
    await act(() => {
      if (action === "click") fireEvent.click(button);
      else fireEvent.keyDown(button, { key: "Escape" });
    });
    expect(current.signal.aborted).toBe(true);
    await act(() => current.end());
    expect(main.children.length).toBe(0);
    expect(doc.activeElement === trigger).toBe(true);
  } finally {
    await act(() => root.unmount());
    Object.assign(globalThis, previous, { IS_REACT_ACT_ENVIRONMENT: false });
    dom.window.close();
  }
});
