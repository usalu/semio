import { describe, expect, it } from "bun:test";
import { JSDOM } from "jsdom";
import cases from "./advertisement.json";
import { historyShortcutAriaV1 } from "../../🧱️elements/🛠️ShellHelpers/🌳️tree-windows/history-shortcuts";

describe("history shortcut advertisement", () => {
  for (const row of cases) it(row.name, () => {
    const result = historyShortcutAriaV1(row.verb as "undo" | "redo", row.overrides, row.platform);
    const button = new JSDOM("<button>Undo</button>").window.document.querySelector("button")!;
    if (result !== undefined) button.setAttribute("aria-keyshortcuts", result);
    expect(button.getAttribute("aria-keyshortcuts")).toBe(row.expected);
  });
});

import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { ButtonView } from "../../🧱️elements/🗣️Interpreter/🔤️display-views/🟦️.tsx";
import { HistoryBodyScopeContext, HistoryShortcutSettingsContext } from "../../🧱️elements/🛠️ShellHelpers/🌳️tree-windows/history-shortcuts";

it("publishes the live history binding on the mounted control", () => {
  const record: any = { id: 1, key: "framework.history.undo.run", component: { type: "button", label: "Undo", icon: "" }, style: {}, activity: "idle", accessibility: { label: "Undo", description: null, shortcut: "Control+Z Meta+Z" }, bindings: [{ trigger: "activate", action: { scope: "toy.controller", name: "undo", version: 1 } }] };
  const context: any = { controls: { identity: {}, surface: () => "test", disabled: () => false, read: () => record } };
  const view = createElement(HistoryShortcutSettingsContext.Provider, { value: { controllerId: "toy.controller", overrides: { undo: "alt+u" } } }, createElement(HistoryBodyScopeContext.Provider, { value: true }, createElement(ButtonView, { record, context })));
  const button = new JSDOM(renderToStaticMarkup(view)).window.document.querySelector("button")!;
  expect(button.getAttribute("aria-keyshortcuts")).toBe("Alt+U");
});

import { act } from "react";
import { createRoot } from "react-dom/client";

it("updates and unbinds the scoped control without changing other actions", async () => {
  const dom = new JSDOM("<!doctype html><div id='root'></div>", { url: "https://example.test/" });
  const previous = { window: globalThis.window, document: globalThis.document, navigator: globalThis.navigator, MutationObserver: globalThis.MutationObserver, HTMLElement: globalThis.HTMLElement, getComputedStyle: globalThis.getComputedStyle };
  Object.defineProperties(globalThis, { window: { value: dom.window, configurable: true }, document: { value: dom.window.document, configurable: true }, navigator: { value: dom.window.navigator, configurable: true }, MutationObserver: { value: dom.window.MutationObserver, configurable: true }, HTMLElement: { value: dom.window.HTMLElement, configurable: true }, getComputedStyle: { value: dom.window.getComputedStyle.bind(dom.window), configurable: true }, IS_REACT_ACT_ENVIRONMENT: { value: true, configurable: true } });
  const record: any = { id: 1, key: "framework.history.undo.run", component: { type: "button", label: "Undo", icon: "" }, style: {}, activity: "idle", accessibility: { label: "Undo", description: null, shortcut: "Control+Z Meta+Z" }, bindings: [{ trigger: "activate", action: { scope: "toy.controller", name: "undo", version: 1 } }] };
  const context: any = { controls: { identity: {}, surface: () => "test", disabled: () => false, read: () => record } };
  const container = dom.window.document.getElementById("root")!;
  const root = createRoot(container);
  const paint = async (overrides: Record<string, string>, scoped = true) => {
    await act(async () => root.render(createElement(HistoryShortcutSettingsContext.Provider, { value: { controllerId: "toy.controller", overrides } }, createElement(HistoryBodyScopeContext.Provider, { value: scoped }, createElement(ButtonView, { record, context })))));
    return container.querySelector("button")!.getAttribute("aria-keyshortcuts");
  };
  try {
    expect(await paint({ undo: "alt+u" })).toBe("Alt+U");
    expect(await paint({ undo: "" })).toBeNull();
    expect(await paint({ undo: "alt+u" }, false)).toBe("Control+Z Meta+Z");
    record.bindings = [{ trigger: "activate", action: { scope: "other.controller", name: "undo", version: 1 } }];
    expect(await paint({ undo: "alt+u" })).toBe("Control+Z Meta+Z");
    record.bindings = [{ trigger: "activate", action: { scope: "toy.controller", name: "undo", version: 1 } }, { trigger: "activate", action: { scope: "toy.controller", name: "redo", version: 1 } }];
    expect(await paint({ undo: "alt+u" })).toBe("Control+Z Meta+Z");
  } finally {
    await act(async () => root.unmount());
    for (const [key, value] of Object.entries(previous)) Object.defineProperty(globalThis, key, { value, configurable: true });
    delete (globalThis as any).IS_REACT_ACT_ENVIRONMENT;
    dom.window.close();
  }
});

import { uiNodeToTreePanelConfig } from "../../🧱️elements/🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";

it("scopes the projection through the actual history panel body", async () => {
  const base = (key: string, component: any, children: any[] = [], bindings: any[] = []) => ({ key, component, children, bindings, layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, activity: "idle", disabled: false, accessibility: { label: null, description: null, live: "off", shortcut: null, hidden: false }, menu: null });
  const binding = { trigger: "activate", action: { scope: "toy.controller", name: "undo", version: 1 }, args: null };
  const button = base("framework.history.undo.run", { type: "button", label: "Undo", icon: "" }, [], [binding]);
  button.accessibility.shortcut = "Control+Z Meta+Z";
  const row = base("framework.history.undo", { type: "treeItem", label: "Undo", icon: null, description: null, defaultOpen: null, draggable: null, dragData: null, dimmed: null, selected: null, window: null, granularity: null, inlineToolbar: null, detail: null, rowActions: [], target: null }, [button]);
  const section = base("framework.history.actions", { type: "treeSection", label: "Actions", defaultOpen: true, headerToolbar: null, window: null }, [row]);
  const body = base("framework.history", { type: "tree", interactionDomain: null }, [section]);
  const dom = new JSDOM("<!doctype html><div id='root'></div>", { url: "https://example.test/" });
  const previous = { window: globalThis.window, document: globalThis.document, navigator: globalThis.navigator, MutationObserver: globalThis.MutationObserver, HTMLElement: globalThis.HTMLElement, getComputedStyle: globalThis.getComputedStyle };
  Object.defineProperties(globalThis, { window: { value: dom.window, configurable: true }, document: { value: dom.window.document, configurable: true }, navigator: { value: dom.window.navigator, configurable: true }, MutationObserver: { value: dom.window.MutationObserver, configurable: true }, HTMLElement: { value: dom.window.HTMLElement, configurable: true }, getComputedStyle: { value: dom.window.getComputedStyle.bind(dom.window), configurable: true }, IS_REACT_ACT_ENVIRONMENT: { value: true, configurable: true } });
  const container = dom.window.document.getElementById("root")!;
  const root = createRoot(container);
  const actions: any[] = [];
  const history = uiNodeToTreePanelConfig(body as any, action => actions.push(action), "framework.body.history").emptyState;
  const other = uiNodeToTreePanelConfig(body as any, () => {}, "other.body").emptyState;
  const read = async (content: any, overrides: Record<string, string>) => {
    await act(async () => root.render(createElement(HistoryShortcutSettingsContext.Provider, { value: { controllerId: "toy.controller", overrides } }, content)));
    return container.querySelector('[data-ui-node-key="framework.history.undo.run"]')?.getAttribute("aria-keyshortcuts");
  };
  try {
    expect(await read(history, { undo: "alt+u" })).toBe("Alt+U");
    expect([...container.querySelectorAll("button")].filter(button => button.textContent?.trim() === "Undo")).toHaveLength(1);
    await act(async () => (container.querySelector('[data-ui-node-key="framework.history.undo.run"]') as HTMLButtonElement).click());
    expect(actions.map(action => [action.controllerId, action.action])).toEqual([["toy.controller", "undo"]]);
    expect(await read(history, { undo: "" })).toBeNull();
    expect(await read(other, { undo: "alt+u" })).toBeUndefined();
    expect([...container.querySelectorAll("button")].filter(button => button.textContent?.trim() === "Undo")).toHaveLength(1);
  } finally {
    await act(async () => root.unmount());
    for (const [key, value] of Object.entries(previous)) Object.defineProperty(globalThis, key, { value, configurable: true });
    delete (globalThis as any).IS_REACT_ACT_ENVIRONMENT;
    dom.window.close();
  }
});
