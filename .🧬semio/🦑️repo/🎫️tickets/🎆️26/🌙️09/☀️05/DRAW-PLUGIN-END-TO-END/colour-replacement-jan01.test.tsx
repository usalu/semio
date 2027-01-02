import * as React from "react";
import { render, fireEvent, cleanup } from "@testing-library/react";
import { afterEach, it, expect } from "vitest";
import cases from "./colour-draft-source.json";
import gestures from "./colour-gesture-source.json";
import { ColourPicker } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️ColourPicker/🟦️.tsx";

afterEach(cleanup);
it("discards an unfinished draft when the controlled colour changes", () => {
  const picks: string[] = [];
  const view = render(<ColourPicker id="paint-replacement" label="Paint" value="#ff0000" onPick={value => picks.push(value)} />);
  fireEvent.click(view.getByRole("button", { name: /Paint/ }));
  const input = document.querySelector("input.font-mono") as HTMLInputElement;
  input.focus();
  fireEvent.change(input, { target: { value: "#00ff00" } });
  view.rerender(<ColourPicker id="paint-replacement" label="Paint" value="#0000ff" onPick={value => picks.push(value)} />);
  fireEvent.blur(input);
  expect(picks).toEqual([]);
  expect(input.value).toBe("rgb(0 0 255)");
});

it("discards an unfinished draft when the picker identity changes", () => {
  const picks: string[] = [];
  const view = render(<ColourPicker id="first" label="Paint" value="#ff0000" onPick={value => picks.push(value)} />);
  fireEvent.click(view.getByRole("button", { name: /Paint/ }));
  const input = document.querySelector("input.font-mono") as HTMLInputElement;
  fireEvent.change(input, { target: { value: "#00ff00" } });
  view.rerender(<ColourPicker id="second" label="Paint" value="#ff0000" onPick={value => picks.push(value)} />);
  fireEvent.keyDown(input, { key: "Enter" });
  expect(picks).toEqual([]);
});

it("keeps and commits a draft across an unrelated rerender", () => {
  const picks: string[] = [];
  const view = render(<ColourPicker id="same" label="Paint" value="#ff0000" onPick={value => picks.push(value)} />);
  fireEvent.click(view.getByRole("button", { name: /Paint/ }));
  const input = document.querySelector("input.font-mono") as HTMLInputElement;
  fireEvent.change(input, { target: { value: "#00ff00" } });
  view.rerender(<ColourPicker id="same" label="New label" value="#ff0000" onPick={value => picks.push(value)} />);
  expect(input.value).toBe("#00ff00");
  fireEvent.keyDown(input, { key: "Enter" });
  expect(picks).toEqual(["#00ff00"]);
});

it.each(cases)("source-owned draft: $name", row => {
  const picks: string[] = [];
  const view = render(<ColourPicker id={row.sourceId} label="Paint" value={row.sourceValue} onPick={value => picks.push(value)} />);
  fireEvent.click(view.getByRole("button", { name: /Paint/ }));
  const input = document.querySelector("input.font-mono") as HTMLInputElement;
  fireEvent.change(input, { target: { value: row.draft } });
  view.rerender(<ColourPicker id={row.nextId} label="Paint" value={row.nextValue} onPick={value => picks.push(value)} />);
  fireEvent.blur(input);
  expect(picks).toEqual(row.pick === null ? [] : [row.pick]);
});

it("clears a rejected draft and its error when the controlled colour changes", () => {
  const picks: string[] = [];
  const view = render(<ColourPicker id="invalid" label="Paint" value="#ff0000" onPick={value => picks.push(value)} />);
  fireEvent.click(view.getByRole("button", { name: /Paint/ }));
  const input = document.querySelector("input.font-mono") as HTMLInputElement;
  fireEvent.change(input, { target: { value: "not-a-colour" } });
  fireEvent.keyDown(input, { key: "Enter" });
  expect(input.getAttribute("aria-invalid")).toBe("true");
  view.rerender(<ColourPicker id="invalid" label="Paint" value="#0000ff" onPick={value => picks.push(value)} />);
  expect(input.getAttribute("aria-invalid")).toBeNull();
  expect(view.queryByRole("alert")).toBeNull();
  expect(input.value).toBe("rgb(0 0 255)");
  expect(picks).toEqual([]);
});

it("does not commit an older colour gesture after external replacement", () => {
  const picks: string[] = [], cancellations: string[] = [];
  const view = render(<ColourPicker id="gesture" label="Paint" value="#ff0000" onCancel={reason => cancellations.push(reason)} onPick={value => picks.push(value)} />);
  fireEvent.click(view.getByRole("button", { name: /Paint/ }));
  const area = view.getAllByRole("slider")[0]!;
  area.setPointerCapture = () => {};
  area.getBoundingClientRect = () => new DOMRect(0, 0, 100, 100);
  const pointer = { pointerId: 7, clientX: 50, clientY: 50 };
  fireEvent.pointerDown(area, pointer);
  view.rerender(<ColourPicker id="gesture" label="Paint" value="#0000ff" onCancel={reason => cancellations.push(reason)} onPick={value => picks.push(value)} />);
  fireEvent.pointerUp(area, pointer);
  fireEvent.lostPointerCapture(area, pointer);
  expect(picks).toEqual([]);
  expect(cancellations).toEqual(["captureLost"]);
});

it("allows the host to echo its own gesture preview before release", () => {
  const picks: string[] = [];
  function Echo() {
    const [value, setValue] = React.useState("#ff0000");
    return <ColourPicker id="echo" label="Paint" value={value} onPreview={setValue} onPick={value => picks.push(value)} />;
  }
  const view = render(<Echo />);
  fireEvent.click(view.getByRole("button", { name: /Paint/ }));
  const area = view.getAllByRole("slider")[0]!;
  area.setPointerCapture = () => {};
  area.getBoundingClientRect = () => new DOMRect(0, 0, 100, 100);
  const pointer = { pointerId: 7, clientX: 50, clientY: 50 };
  fireEvent.pointerDown(area, pointer);
  fireEvent.pointerUp(area, pointer);
  expect(picks).toHaveLength(1);
});

it.each(gestures)("source-owned gesture: $name", row => {
  const picks: string[] = [], previews: string[] = [];
  const view = render(<ColourPicker id="law" label="Paint" value={row.source} onPreview={value => previews.push(value)} onPick={value => picks.push(value)} />);
  fireEvent.click(view.getByRole("button", { name: /Paint/ }));
  const area = view.getAllByRole("slider")[0]!;
  area.setPointerCapture = () => {};
  area.getBoundingClientRect = () => new DOMRect(0, 0, 100, 100);
  const pointer = { pointerId: 7, clientX: 50, clientY: 50 };
  fireEvent.pointerDown(area, pointer);
  expect(previews).toHaveLength(1);
  const next = row.mode === "echo" ? previews[0]! : row.next;
  view.rerender(<ColourPicker id="law" label="Paint" value={next} onPreview={value => previews.push(value)} onPick={value => picks.push(value)} />);
  fireEvent.pointerUp(area, pointer);
  expect(picks).toHaveLength(row.commit ? 1 : 0);
});
