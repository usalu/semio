// @vitest-environment jsdom

/** 🧪️ Tool keys typed into the on-canvas text field reach no shortcut, and the draft fixture of the wgpu twin counts UTF-16 as this host does. */
import { fireEvent, render, cleanup } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { Paint2dTextEditor } from "../../🟦️.tsx";
import { controlOwnsKeyboardEvent, toolShortcutBlockedByFocus } from "../../../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { canvasSpaceHeldV1, trackCanvasSpaceV1 } from "../../../../📐️Canvas2dHost/🧭️navigation/🟦️.ts";
import fixture from "../../../../🎞️Scenes/🎯️targets/🧊️wgpu/🧵️text-draft/🧪️tests/🧫️fixtures/🔣️.json";

afterEach(cleanup);

it("⌨️ keeps every tool key inside the field", () => {
  const published = { id: "new:0,0", value: "", transform: [1, 0, 0, 1, 0, 0] as const, style: { fontFamily: "Noto Sans", fontSize: fixture.fontSize, lineHeight: fixture.lineHeight, letterSpacing: 0, color: [0, 0, 0, 1] as const, align: "start" as const }, label: "Text", escape: "cancel" as const, closing: false, lines: [], actions: { input: "", commit: "commitTextEdit", cancel: "cancelTextEdit" } };
  const view = render(<Paint2dTextEditor published={published} camera={{ x: 0, y: 0, zoom: 1 }} viewportWidth={800} viewportHeight={600} surface={{ current: null }} onDispatch={() => {}} />);
  const release = trackCanvasSpaceV1(() => view.container);
  const field = view.container.querySelector<HTMLTextAreaElement>("[data-canvas-text-editor]")!;
  const outside = vi.fn();
  const owned: boolean[] = [];
  const capture = (event: KeyboardEvent) => { owned.push(controlOwnsKeyboardEvent(event) && toolShortcutBlockedByFocus(event)); };
  window.addEventListener("keydown", capture, true);
  window.addEventListener("keydown", outside);
  for (const key of fixture.toolKeys) fireEvent.keyDown(field, { key });
  expect(owned).toEqual(fixture.toolKeys.map(() => true));
  expect(outside).not.toHaveBeenCalled();
  expect(canvasSpaceHeldV1(field)).toBe(false);
  window.removeEventListener("keydown", capture, true);
  window.removeEventListener("keydown", outside);
  release();
});

it("🧵️ counts the draft fixture's caret stops in UTF-16 units of the value", () => {
  for (const { value, lines } of fixture.layouts) {
    for (const { text, stops } of lines) {
      const offsets = stops.map(([offset]) => offset!);
      expect(value.slice(offsets[0], offsets.at(-1))).toBe(text);
      expect(offsets).toEqual(Array.from(text).reduce((all, scalar) => [...all, all.at(-1)! + scalar.length], [offsets[0]!]));
    }
  }
});
