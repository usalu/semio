import * as React from "react";
import { fireEvent, render } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import nestedScroll from "./🧫️nested-menu-scroll.json";
import { ContextMenuController } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🟦️.tsx";
import { ChromeAwareWindowScrollSurface } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🧱️window-chrome/🟦️.tsx";
import { uiDataLabel } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎗️UiLabel/🟦️.tsx";
const items = [{ id: "reorganize", label: uiDataLabel("Reorganize"), action: "reorganize" }, { id: "menu.group.transfer", label: uiDataLabel("Transfer"), action: "menu.group.transfer", children: [{ id: "importDocumentRequest", label: uiDataLabel("Import Artifact"), action: "importDocumentRequest" }] }];
const renderMenu = () => render(<ContextMenuController open position={{ x: 40, y: 40 }} items={items} onOpenChange={() => {}} title={uiDataLabel("Actions")} />);

it("reveals the parent and focused child in their separate scroll viewports", () => {
  const observers: { callback: () => void; targets: Element[] }[] = [], original = globalThis.ResizeObserver;
  globalThis.ResizeObserver = class { entry: { callback: () => void; targets: Element[] }; constructor(callback: () => void) { this.entry = { callback, targets: [] }; observers.push(this.entry); } observe(target: Element) { this.entry.targets.push(target); } unobserve() {} disconnect() {} } as unknown as typeof ResizeObserver;
  const rect = (top: number, height: number) => ({ x: 0, y: top, left: 0, right: 100, top, bottom: top + height, width: 100, height, toJSON: () => ({}) }) as DOMRect;
  const configure = (view: HTMLElement, row: HTMLElement) => {
    Object.defineProperties(view, { clientWidth: { configurable: true, value: 100 }, clientHeight: { configurable: true, value: nestedScroll.viewportHeight }, scrollWidth: { configurable: true, value: 100 }, scrollHeight: { configurable: true, value: nestedScroll.contentHeight } });
    view.style.overflowY = "auto"; view.getBoundingClientRect = () => rect(0, nestedScroll.viewportHeight);
    row.getBoundingClientRect = () => rect(nestedScroll.rowTop, nestedScroll.rowHeight);
    view.scrollTop = 0;
  };
  const mounted = renderMenu();
  try {
    fireEvent.keyDown(window, { key: "ArrowDown" }); fireEvent.keyDown(window, { key: "ArrowDown" });
    const parent = document.getElementById("menu.group.transfer")!, parentView = parent.closest<HTMLElement>("[data-context-menu-scroll]")!;
    configure(parentView, parent);
    fireEvent.keyDown(window, { key: "ArrowRight" });
    const child = document.getElementById("importDocumentRequest")!, childView = child.closest<HTMLElement>("[data-context-menu-scroll]")!;
    configure(childView, child); parentView.scrollTop = 0;
    const observer = observers.findLast(value => value.targets.includes(childView));
    expect(observer).toBeDefined(); observer!.callback();
    expect(document.activeElement).toBe(child);
    expect([parentView.scrollTop, childView.scrollTop]).toEqual([nestedScroll.expectedScroll, nestedScroll.expectedScroll]);
  } finally { mounted.unmount(); globalThis.ResizeObserver = original; }
});


it("carries an explicit focus surface into the portal", () => {
  const mounted = render(<ChromeAwareWindowScrollSurface data-window-focus-boundary=""><ContextMenuController open position={{ x: 40, y: 40 }} items={items} onOpenChange={() => {}} title={uiDataLabel("Actions")} /></ChromeAwareWindowScrollSurface>);
  try {
    const owner = mounted.container.querySelector('[data-window-focus-boundary]')!;
    const portal = document.querySelector('[data-slot="context-menu-primary"]')?.closest('[data-window-focus-owner]');
    expect(owner.getAttribute("data-window-focus-owner")).toBeTruthy();
    expect(portal?.getAttribute("data-window-focus-owner")).toBe(owner.getAttribute("data-window-focus-owner"));
  } finally { mounted.unmount(); }
});
