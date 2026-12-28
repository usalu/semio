// @vitest-environment jsdom
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { useInkEditAndClipboard } from "../🟦️.ts";
import cases from "./clipboard.json";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

it.each(cases)("keeps image paste in the issuing ink surface through $change", ({ change, reads, writes }) => {
  const readers: FileReader[] = [];
  vi.spyOn(FileReader.prototype, "readAsDataURL").mockImplementation(function (this: FileReader) {
    Object.defineProperty(this, "result", { value: "data:image/png;base64,AA==" });
    readers.push(this);
  });
  const abort = vi.spyOn(FileReader.prototype, "abort");
  const atomicGesture = vi.fn();
  function Surface({ next }: { next: string }) {
    const rootRef = useRef<HTMLDivElement>(null);
    const { handlePaste } = useInkEditAndClipboard({
      rootRef, atomicGesture, interactive: next !== "readonly", windowInstanceId: next === "window" ? "b" : "a",
      node: { surfaceId: next === "surface" ? "b" : "a" },
      doc: { id: next === "document" ? "b" : "a", camera: { x: 0, y: 0, zoom: 1 }, blocks: [], title: next },
    } as unknown as Parameters<typeof useInkEditAndClipboard>[0]);
    return <div ref={rootRef} onPaste={handlePaste}><div data-testid="target" role={change === "textbox" ? "textbox" : undefined} onPaste={(event) => { if (change === "handled") event.preventDefault(); }} /></div>;
  }
  const view = render(<Surface next="initial" />);
  fireEvent.paste(view.getByTestId("target"), { clipboardData: { items: [{ type: "image/png", getAsFile: () => new File(["x"], "ink.png", { type: "image/png" }) }] } });
  if (change === "unmount") view.unmount();
  else if (change !== "none") view.rerender(<Surface next={change} />);
  expect(readers).toHaveLength(reads);
  expect(abort).toHaveBeenCalledTimes(reads - writes);
  act(() => { for (const reader of readers) reader.dispatchEvent(new ProgressEvent("load")); });
  expect(atomicGesture).toHaveBeenCalledTimes(writes);
});
