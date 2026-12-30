import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { JSDOM } from "jsdom";
import * as React from "react";

const dom = new JSDOM("<!doctype html><html><body></body></html>", { pretendToBeVisual: true });
const window = dom.window;
Object.assign(globalThis, {
  window,
  document: window.document,
  Node: window.Node,
  Element: window.Element,
  HTMLElement: window.HTMLElement,
  Event: window.Event,
  MutationObserver: window.MutationObserver,
  getComputedStyle: window.getComputedStyle.bind(window),
  IS_REACT_ACT_ENVIRONMENT: true,
});
const { cleanup, render } = await import("@testing-library/react");
const { computeAccessibleDescription } = await import("dom-accessibility-api");
const { TreeItem } = await import(pathToFileURL(resolve(process.argv[2]!)).href);
const vectors = await Bun.file(process.argv[3]!).json();
try {
  for (const { layout, group, name, description } of vectors) {
    const item = (detail?: string) => <TreeItem layoutKind={layout === "property" ? "property" : "default"} label={`○ ${name}`} ariaLabel={name} description={detail} expandable={group} />;
    const view = render(item(description));
    const row = view.getByRole("treeitem", { name, description });
    const reference = row.getAttribute("aria-describedby");
    assert.ok(reference && document.getElementById(reference));
    assert.equal(computeAccessibleDescription(row), description);
    const updated = `${description} 2`;
    view.rerender(item(updated));
    assert.equal(view.getByRole("treeitem", { name, description: updated }).getAttribute("aria-describedby"), reference);
    view.rerender(item());
    assert.equal(view.getByRole("treeitem", { name }).hasAttribute("aria-describedby"), false);
    assert.equal(document.getElementById(reference), null);
    cleanup();
  }
  const view = render(<TreeItem label="Plain" />);
  assert.equal(view.getByRole("treeitem", { name: "Plain" }).hasAttribute("aria-describedby"), false);
  console.log(`${vectors.length + 1} live TreeItem DOM descriptions passed.`);
} finally {
  cleanup();
  window.close();
}
