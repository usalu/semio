import { act, createElement } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import { TreeRenameInput } from "../../✏️rename/🟦️.tsx";

it.each([
  { key: "Enter", expected: ["Renamed", true] },
  { key: "Escape", expected: [null, true] },
])("finishes with $key once and keeps the key from the tree", async ({ key, expected }) => {
  const done = vi.fn();
  const leaked = vi.fn();
  const container = document.body.appendChild(document.createElement("div"));
  const root = createRoot(container);
  await act(async () => root.render(createElement("div", { onKeyDown: leaked }, createElement(TreeRenameInput, { value: "Old", label: "Old", onDone: done }))));
  const input = container.querySelector("input")!;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, "Renamed");
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await act(async () => { input.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true })); input.blur(); });
  expect(done.mock.calls).toEqual([expected]);
  expect(leaked).not.toHaveBeenCalled();
  await act(async () => root.unmount());
  container.remove();
});
