import { expect, it, vi } from "vitest";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "./🔣️.json";

it("re-offers the held sample when a modifier is pressed or released, and only during a gesture", async () => {
  const actions: { action: string; args: Record<string, unknown> }[] = [];
  const session = new JsonLayersCanvasSession(() => "[]", { x: 0, y: 0, zoom: 1 }, () => {}, (action, args) => { actions.push({ action, args: args ?? {} }); });
  vi.spyOn(session, "renderFrame").mockImplementation(() => {});
  const [x, y] = fixture.press as [number, number];
  session.modifiersChanged(fixture.altModifiers);
  expect(actions).toHaveLength(0);
  session.pointerDown(x, y, 0, false, fixture.idleModifiers);
  for (const [index, step] of fixture.steps.entries()) {
    session.modifiersChanged(step.modifiers);
    await vi.waitFor(() => expect(actions.filter(row => row.action === "canvasPointerMove")).toHaveLength(index + 1));
    expect(actions.at(-1)!.args).toMatchObject(step.move);
  }
  session.pointerUp(x, y, fixture.idleModifiers);
  await vi.waitFor(() => expect(actions.at(-1)!.action).toBe("canvasPointerUp"));
  const count = actions.length;
  session.modifiersChanged(fixture.altModifiers);
  expect(actions).toHaveLength(count);
});
