// @vitest-environment jsdom

import { fireEvent, render, cleanup } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { Paint2dTextEditor } from "../../🟦️.tsx";
import editorFixture from "../🧫️fixtures/🔣️.json";

afterEach(cleanup);

for (const close of [...editorFixture.composition.closes, editorFixture.composition.cancel]) it("🔤️ settles composing text on " + close, () => {
  const { initial, draft, cancel } = editorFixture.composition;
  const published = { id: "layer:1", value: initial, transform: [1, 0, 0, 1, 0, 0] as const, style: { fontFamily: "Noto Sans", fontSize: 16, lineHeight: 1.2, letterSpacing: 0, color: [0, 0, 0, 1] as const, align: "start" as const }, label: "Text", escape: "cancel" as const, live: true, actions: { input: "input", commit: "commit", cancel: "cancel" } };
  const dispatch = vi.fn();
  const view = render(<Paint2dTextEditor published={published} camera={{ x: 0, y: 0, zoom: 1 }} viewportWidth={800} viewportHeight={600} surface={{ current: null }} onDispatch={dispatch} />);
  const field = view.getByRole("textbox", { name: "Text" }) as HTMLTextAreaElement;
  fireEvent.compositionStart(field);
  fireEvent.input(field, { target: { value: draft }, isComposing: true });
  expect(field.value).toBe(draft);
  expect(dispatch).not.toHaveBeenCalled();
  if (close === "pointer") fireEvent.pointerDown(document.body);
  else if (close === "blur") {
    const button = document.createElement("button");
    document.body.append(button);
    button.focus();
    button.remove();
  } else fireEvent.keyDown(field, { key: close === cancel ? cancel : "Enter", ctrlKey: close === "control-enter", metaKey: close === "meta-enter" });
  if (close === cancel) expect(dispatch.mock.calls).toEqual([["cancel", { id: "layer:1" }]]);
  else expect(dispatch.mock.calls).toEqual([
    ["input", { id: "layer:1", value: draft, typing: "layer:1", selection: [initial.length, initial.length] }],
    ["commit", { id: "layer:1", value: draft, selection: [initial.length, initial.length] }],
  ]);
});
