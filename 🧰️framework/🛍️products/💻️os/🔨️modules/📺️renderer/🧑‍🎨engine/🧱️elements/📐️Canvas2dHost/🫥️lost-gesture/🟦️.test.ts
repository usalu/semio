import { expect, test } from "bun:test";
import { createLostGesturesV1, drawsOnDragV1 } from "./🟦️.ts";

test("each unsuccessful drawing reports once and kept draws stay quiet", async () => {
  const lost = createLostGesturesV1(1); let notices = 0; lost.subscribe(() => notices++);
  const a = lost.watch(); a.kept(); a.lost();
  const b = lost.watch(); b.answered(() => false); b.lost();
  const c = lost.watch(); c.answered(() => true);
  await new Promise(resolve => setTimeout(resolve, 5));
  expect(notices).toBe(1);
  expect(drawsOnDragV1("shapeRect")).toBe(true);
  expect(drawsOnDragV1("selectDirect")).toBe(false);
  expect(drawsOnDragV1("pen")).toBe(false);
  expect(drawsOnDragV1("shapePolygon")).toBe(false);
});
