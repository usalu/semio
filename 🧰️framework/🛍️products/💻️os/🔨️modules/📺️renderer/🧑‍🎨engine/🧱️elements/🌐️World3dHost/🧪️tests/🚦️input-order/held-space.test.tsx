/** ⌨️ A held Space gesture retains its physical event order through a tool transition. */
import { act, cleanup, render } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, expect, it, vi } from "vitest";
import rows from "./held-space.json";
import { createInputBarrierV1, type InputBarrierV1 } from "../../../🚦️input-order/🟦️.ts";
import { useShellHeldControlsV1 } from "../../../🏛️ShellHost/🚦️held-controls/🟦️.ts";

vi.mock("@semio-tech/ui-react", () => ({ shellOwnsInputV1: (root: Element | null, target: Element) => !!root?.contains(target) }));
afterEach(cleanup);
class TestPointerEvent extends MouseEvent {
  readonly pointerId: number;
  constructor(type: string, init: PointerEventInit) { super(type, init); this.pointerId = init.pointerId ?? 0; }
}

function Shell({ barrier }: { barrier: InputBarrierV1 }) {
  const root = useRef<HTMLDivElement>(null);
  useShellHeldControlsV1(root, "en", () => undefined, barrier);
  return <div ref={root}><div data-pixel-editing tabIndex={0} /></div>;
}

it.each(rows)("retains the complete $name in order", async (row) => {
  const barrier = createInputBarrierV1();
  const view = render(<Shell barrier={barrier} />);
  const editor = view.container.querySelector("[data-pixel-editing]")!;
  let space = false, claimed = false, paints = 0, pans = 0;
  const observed: string[] = [];
  editor.addEventListener("keydown", () => { observed.push("keydown"); space = true; claimed = false; });
  editor.addEventListener("keyup", () => { observed.push("keyup"); if (space && !claimed) paints++; space = false; });
  editor.addEventListener("pointerdown", () => { observed.push("pointerdown"); if (space) { claimed = true; pans++; } });
  editor.addEventListener("pointermove", () => observed.push("pointermove"));
  editor.addEventListener("pointerup", () => observed.push("pointerup"));
  let resolve!: (value: unknown) => void;
  const promise = new Promise((done) => { resolve = done; });
  barrier.track("startTool", "user", promise);
  for (const type of row.events) {
    const event = type.startsWith("key") ? new KeyboardEvent(type, { key: " ", code: "Space", bubbles: true, cancelable: true }) : new TestPointerEvent(type, { pointerId: 1, button: 0, bubbles: true, cancelable: true });
    editor.dispatchEvent(event);
  }
  expect(observed).toEqual([]);
  await act(async () => { resolve({ kind: "applied" }); await promise; });
  await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
  expect(observed).toEqual(row.events);
  expect({ paints, pans }).toEqual({ paints: row.paints, pans: row.pans });
});

it("cancels a held Space when the window loses focus", async () => {
  const barrier = createInputBarrierV1();
  const view = render(<Shell barrier={barrier} />);
  const editor = view.container.querySelector("[data-pixel-editing]")!;
  const seen = vi.fn();
  editor.addEventListener("keydown", seen);
  let resolve!: (value: unknown) => void;
  const promise = new Promise((done) => { resolve = done; });
  barrier.track("startTool", "user", promise);
  editor.dispatchEvent(new KeyboardEvent("keydown", { key: " ", code: "Space", bubbles: true, cancelable: true }));
  window.dispatchEvent(new Event("blur"));
  await act(async () => { resolve({ kind: "applied" }); await promise; });
  await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
  expect(seen).not.toHaveBeenCalled();
});

it("keeps a held drag with its originating editor outside its bounds", async () => {
  const barrier = createInputBarrierV1();
  const view = render(<Shell barrier={barrier} />);
  const editor = view.container.querySelector("[data-pixel-editing]")!;
  const seen: string[] = [];
  for (const type of ["keydown", "pointerdown", "pointermove", "pointerup", "keyup"]) editor.addEventListener(type, () => seen.push(type));
  let resolve!: (value: unknown) => void;
  const promise = new Promise((done) => { resolve = done; });
  barrier.track("startTool", "user", promise);
  editor.dispatchEvent(new KeyboardEvent("keydown", { key: " ", code: "Space", bubbles: true, cancelable: true }));
  editor.dispatchEvent(new TestPointerEvent("pointerdown", { pointerId: 1, bubbles: true, cancelable: true }));
  for (let i = 0; i < 300; i++) document.dispatchEvent(new TestPointerEvent("pointermove", { pointerId: 1, bubbles: true, cancelable: true }));
  document.dispatchEvent(new TestPointerEvent("pointerup", { pointerId: 1, bubbles: true, cancelable: true }));
  editor.dispatchEvent(new KeyboardEvent("keyup", { key: " ", code: "Space", bubbles: true, cancelable: true }));
  await act(async () => { resolve({ kind: "applied" }); await promise; });
  await act(async () => void (await new Promise((done) => setTimeout(done, 5))));
  expect(seen).toEqual(["keydown", "pointerdown", "pointermove", "pointerup", "keyup"]);
});
