// @vitest-environment jsdom

import { act, fireEvent, render, cleanup } from "@semio-tech/ui-react/test";
import { StrictMode } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { Paint2dTextEditor } from "../../🟦️.tsx";
import editorFixture from "../🧫️fixtures/🔣️.json";

afterEach(cleanup);

for (const close of [...editorFixture.composition.closes, editorFixture.composition.cancel]) it("🔤️ settles composing text on " + close, async () => {
  const { initial, draft, cancel } = editorFixture.composition;
  const published = { id: "layer:1", value: initial, transform: [1, 0, 0, 1, 0, 0] as const, style: { fontFamily: "Noto Sans", fontSize: 16, lineHeight: 1.2, letterSpacing: 0, color: [0, 0, 0, 1] as const, align: "start" as const }, label: "Text", escape: "cancel" as const, live: true, actions: { input: "input", commit: "commit", cancel: "cancel" } };
  const dispatch = vi.fn();
  const overlay = (value: (typeof published & { closing?: boolean }) | null) => <Paint2dTextEditor published={value} camera={{ x: 0, y: 0, zoom: 1 }} viewportWidth={800} viewportHeight={600} surface={{ current: null }} onDispatch={dispatch} />;
  const view = render(overlay(published));
  const field = view.getByRole("textbox", { name: "Text" }) as HTMLTextAreaElement;
  fireEvent.compositionStart(field);
  fireEvent.input(field, { target: { value: draft }, isComposing: true });
  expect(field.value).toBe(draft);
  expect(dispatch).not.toHaveBeenCalled();
  if (close === "publish-null") view.rerender(overlay(null));
  else if (close === "publish-next") view.rerender(overlay({ ...published, id: "layer:2" }));
  else if (close === "publish-close") view.rerender(overlay({ ...published, closing: true }));
  else if (close === "unmount") await act(async () => { view.unmount(); await Promise.resolve(); });
  else if (close === "pointer") fireEvent.pointerDown(document.body);
  else if (close === "blur") {
    const button = document.createElement("button");
    document.body.append(button);
    button.focus();
    button.remove();
  } else fireEvent.keyDown(field, { key: close === cancel ? cancel : "Enter", ctrlKey: close === "control-enter", metaKey: close === "meta-enter" });
  if (close === cancel) { await act(async () => { view.unmount(); await Promise.resolve(); }); expect(dispatch.mock.calls).toEqual([["cancel", { id: "layer:1" }]]); }
  else expect(dispatch.mock.calls).toEqual([
    ["input", { id: "layer:1", value: draft, typing: "layer:1", selection: [initial.length, initial.length] }],
    ["commit", { id: "layer:1", value: draft, selection: [initial.length, initial.length] }],
  ]);
});


it("🔁️ keeps an active composition across an echoed overlay publication", async () => {
  const { initial, draft } = editorFixture.composition;
  const published = { id: "layer:1", value: initial, transform: [1, 0, 0, 1, 0, 0] as const, style: { fontFamily: "Noto Sans", fontSize: 16, lineHeight: 1.2, letterSpacing: 0, color: [0, 0, 0, 1] as const, align: "start" as const }, label: "Text", escape: "cancel" as const, live: true, actions: { input: "input", commit: "commit", cancel: "cancel" } };
  const dispatch = vi.fn();
  const overlay = (value: typeof published) => <Paint2dTextEditor published={value} camera={{ x: 0, y: 0, zoom: 1 }} viewportWidth={800} viewportHeight={600} surface={{ current: null }} onDispatch={dispatch} />;
  const view = render(overlay(published));
  const field = view.getByRole("textbox", { name: "Text" }) as HTMLTextAreaElement;
  fireEvent.compositionStart(field);
  fireEvent.input(field, { target: { value: draft }, isComposing: true });
  view.rerender(overlay({ ...published, style: { ...published.style, fontSize: 18 } }));
  expect(field.value).toBe(draft);
  expect(dispatch).not.toHaveBeenCalled();
  await act(async () => { view.unmount(); await Promise.resolve(); });
  expect(dispatch.mock.calls.at(-1)).toEqual(["commit", { id: "layer:1", value: draft, selection: [initial.length, initial.length] }]);
});


it("🧪️ honors the byte limit on unmount and survives Strict Mode replay", async () => {
  const { initial, draft } = editorFixture.composition;
  const limit = Buffer.byteLength(initial, "utf8");
  expect(Buffer.byteLength(draft, "utf8")).toBeGreaterThan(limit);
  const published = { id: "layer:1", value: initial, transform: [1, 0, 0, 1, 0, 0] as const, style: { fontFamily: "Noto Sans", fontSize: 16, lineHeight: 1.2, letterSpacing: 0, color: [0, 0, 0, 1] as const, align: "start" as const }, label: "Text", escape: "cancel" as const, live: true, limit, actions: { input: "input", commit: "commit", cancel: "cancel" } };
  const dispatch = vi.fn();
  const view = render(<StrictMode><Paint2dTextEditor published={published} camera={{ x: 0, y: 0, zoom: 1 }} viewportWidth={800} viewportHeight={600} surface={{ current: null }} onDispatch={dispatch} /></StrictMode>);
  await act(async () => { await Promise.resolve(); });
  expect(dispatch).not.toHaveBeenCalled();
  const field = view.getByRole("textbox", { name: "Text" }) as HTMLTextAreaElement;
  fireEvent.compositionStart(field);
  fireEvent.input(field, { target: { value: draft }, isComposing: true });
  await act(async () => { view.unmount(); await Promise.resolve(); });
  expect(dispatch.mock.calls).toEqual([
    ["input", { id: "layer:1", value: initial, refused: true, selection: [initial.length, initial.length] }],
    ["commit", { id: "layer:1", value: initial, selection: [initial.length, initial.length] }],
  ]);
});

it("🔁️ adopts an authoritative new revision even during composition", async () => {
  const { initial, draft } = editorFixture.composition;
  const published = { id: "layer:1", value: initial, revision: 1, transform: [1, 0, 0, 1, 0, 0] as const, style: { fontFamily: "Noto Sans", fontSize: 16, lineHeight: 1.2, letterSpacing: 0, color: [0, 0, 0, 1] as const, align: "start" as const }, label: "Text", escape: "cancel" as const, live: true, actions: { input: "input", commit: "commit", cancel: "cancel" } };
  const dispatch = vi.fn();
  const overlay = (value: typeof published) => <Paint2dTextEditor published={value} camera={{ x: 0, y: 0, zoom: 1 }} viewportWidth={800} viewportHeight={600} surface={{ current: null }} onDispatch={dispatch} />;
  const view = render(overlay(published));
  const field = view.getByRole("textbox", { name: "Text" }) as HTMLTextAreaElement;
  fireEvent.compositionStart(field);
  fireEvent.input(field, { target: { value: draft }, isComposing: true });
  view.rerender(overlay({ ...published, revision: 2, value: "Remote" }));
  expect(field.value).toBe("Remote");
  await act(async () => { view.unmount(); await Promise.resolve(); });
  expect(dispatch.mock.calls).toEqual([["commit", { id: "layer:1", value: "Remote", selection: ["Remote".length, "Remote".length], revision: 2 }]]);
});
