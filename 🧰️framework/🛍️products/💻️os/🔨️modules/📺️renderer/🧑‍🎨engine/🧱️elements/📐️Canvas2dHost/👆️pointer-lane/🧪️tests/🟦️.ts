/** 👆️ Law: a path queued behind a running commit arrives whole, in several calls. */
import { expect, test } from "bun:test";
import { createCanvasPointerGestureLane, pointerSample } from "../🟦️.ts";

async function moved(count: number, keepsPath: boolean): Promise<readonly (readonly [number, number])[][]> {
  const calls: (readonly [number, number])[][] = [];
  let free!: () => void;
  const blocked = new Promise<void>((resolve) => { free = resolve; });
  const lane = createCanvasPointerGestureLane((action, args) => {
    if (action === "canvasPointerMove") calls.push(args!.samples as (readonly [number, number])[]);
    return action === "canvasPointerDown" ? blocked : Promise.resolve();
  }, () => ({ width: 1, height: 1 }), () => keepsPath);
  const at = (index: number) => pointerSample(index, index * 2, undefined, { x: index, y: index * 2 });
  lane.begin(1, at(0), { shift: false, ctrl: false, meta: false, alt: false, width: 1, height: 1 });
  for (let index = 1; index <= count; index += 1) lane.offer(at(index));
  free();
  for (let turn = 0; turn < 200; turn += 1) await Promise.resolve();
  return calls;
}

test("every queued point of a drawing tool is sent, a drag keeps the newest", async () => {
  for (const count of [1_000, 5_000]) {
    const calls = await moved(count, true);
    expect(calls.flat()).toEqual(Array.from({ length: count }, (_, index) => [index + 1, (index + 1) * 2]));
    expect(calls.length).toBe(Math.ceil(count / 256));
    expect((await moved(count, false)).flat().length).toBe(256);
  }
});
