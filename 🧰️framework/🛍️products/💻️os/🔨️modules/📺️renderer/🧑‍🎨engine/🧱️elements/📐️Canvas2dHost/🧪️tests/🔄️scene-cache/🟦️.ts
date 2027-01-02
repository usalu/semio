import { expect, it, vi } from "vitest";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "./🔣️.json";

it("paints the current scene and parses each published snapshot once", async () => {
  const first = JSON.stringify(fixture.first), second = JSON.stringify(fixture.second), nonArray = JSON.stringify(fixture.nonArray);
  let scene = first;
  const methods = new Map<string, ReturnType<typeof vi.fn>>([["getTransform", vi.fn(() => ({ a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 }))]]);
  const ctx = new Proxy({}, { get: (_target, key) => {
    if (typeof key !== "string") return undefined;
    if (!methods.has(key)) methods.set(key, vi.fn());
    return methods.get(key);
  }, set: () => true }) as CanvasRenderingContext2D;
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 100;
  Object.defineProperty(canvas, "getContext", { value: () => ctx });
  const parse = vi.spyOn(JSON, "parse");
  const session = new JsonLayersCanvasSession(() => scene, { x: 0, y: 0, zoom: 1 }, () => {});
  const sceneParses = () => parse.mock.calls.filter(([value]) => value === first || value === second || value === nonArray).map(([value]) => value);
  try {
    await session.attachCanvas(canvas, 100, 100, 1);
    session.renderFrame();
    expect(sceneParses()).toEqual([first]);
    expect(methods.get("moveTo")).toHaveBeenCalledWith(11, 12);
    scene = second; session.renderFrame(); session.renderFrame();
    expect(sceneParses()).toEqual([first, second]);
    expect(methods.get("moveTo")).toHaveBeenCalledWith(21, 22);
    scene = nonArray; expect(() => session.renderFrame()).not.toThrow(); session.renderFrame();
    expect(sceneParses()).toEqual([first, second, nonArray]);
    scene = first; session.renderFrame();
    expect(sceneParses()).toEqual([first, second, nonArray]);
    expect(methods.get("moveTo")!.mock.calls.filter(([x, y]) => x === 11 && y === 12)).toHaveLength(3);
  } finally { session.detachGpu(); parse.mockRestore(); }
});
