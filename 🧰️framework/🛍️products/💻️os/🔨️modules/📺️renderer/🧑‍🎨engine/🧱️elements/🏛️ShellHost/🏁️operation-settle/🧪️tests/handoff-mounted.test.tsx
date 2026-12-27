import { test, expect } from "bun:test";
import { JSDOM } from "jsdom";
import { getByRole } from "@testing-library/dom";
import fixture from "./handoff.json";
import * as React from "react";
import { createRoot } from "react-dom/client";
import { act } from "react";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { createOperationDocumentLoadsV1 } from "../🟦️.ts";
import { OperationDocumentLoadBand } from "../📥️handoff/🟦️.tsx";

test("the mounted continuation yields only to its own actor window", async () => {
  const dom = new JSDOM("<!doctype html><body><div id=foreign></div><div id=shell><div id=framework.window.primaryOne data-slot=window><div id=primary data-surface-plugin-id=sourcing data-surface-app-id=curation data-surface-session-instance-id=1 data-surface-window-id=primary,one></div></div><div id=spawned data-slot=window><div id=spawned-body data-surface-plugin-id=other data-surface-app-id=curation data-surface-session-instance-id=1 data-surface-window-id=spawned></div></div><div id=mount></div></div></body>", { url: "http://localhost" });
  Object.assign(globalThis, { window: dom.window, document: dom.window.document, Element: dom.window.Element, Node: dom.window.Node, MutationObserver: dom.window.MutationObserver, IS_REACT_ACT_ENVIRONMENT: true });
  const rootElement = document.querySelector<HTMLElement>("#shell")!;
  const scope = createShellScope({ shellId: "fixture", storage: dom.window.localStorage as never, initialLocale: "en" });
  scope.rootRef.current = rootElement;
  const loads = createOperationDocumentLoadsV1();
  const token = { instanceId: 1, operation: 9n, generation: 3n };
  const owner = loads.begin("sourcing", token, () => true)!;
  const id = "framework.operation.0000000000000009.cancel";
  const guest = (parent: Element) => { const button = document.createElement("button"); button.id = id; parent.append(button); return button; };
  const otherShell = guest(document.querySelector("#foreign")!);
  const spawned = guest(document.querySelector("#spawned-body")!);
  const root = createRoot(document.querySelector("#mount")!);
  await act(async () => { root.render(<ShellScopeProvider scope={scope}><OperationDocumentLoadBand loads={loads} locale="en" /></ShellScopeProvider>); });
  for (const [locale, labels] of Object.entries(fixture.labels)) {
    await act(async () => { root.render(<ShellScopeProvider scope={scope}><OperationDocumentLoadBand loads={loads} locale={locale} /></ShellScopeProvider>); });
    const button = getByRole(rootElement, "button", { name: labels.cancel, description: new RegExp(labels.progress, "u") });
    expect(button.id).toBe(id);
    expect(button.querySelector("[data-missing-icon]")).toBeNull();
  }
  let original!: HTMLButtonElement;
  await act(async () => { original = guest(document.getElementById("primary")!); await Promise.resolve(); });
  expect(rootElement.querySelector("[data-operation-handoff] button")).toBeNull();
  await act(async () => { original.remove(); await Promise.resolve(); });
  const cancel = rootElement.querySelector<HTMLButtonElement>("[data-operation-handoff] button")!;
  expect(cancel.id).toBe(id);
  await act(async () => { cancel.click(); });
  expect(owner.signal.aborted).toBe(true);
  await act(async () => { owner.finish(false); await Promise.resolve(); root.unmount(); });
  otherShell.remove(); spawned.remove(); dom.window.close();
});
