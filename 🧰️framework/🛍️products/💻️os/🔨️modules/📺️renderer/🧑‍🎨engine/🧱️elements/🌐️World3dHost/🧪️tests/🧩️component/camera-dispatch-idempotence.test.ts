import { describe, expect, test } from "bun:test";
import { shouldDispatchWorldCamera } from "../../🔭️scene-schema/🟦️.ts";

const camera = (position: [number, number, number], zoom = 1) => ({ position, target: [0, 0, 0], zoom }) as never;

describe("world camera dispatch idempotence", () => {
  test("a camera identical to the baseline never reaches the guest", () => {
    expect(shouldDispatchWorldCamera(camera([8, -3, 5]), camera([8, -3, 5]))).toBe(false);
  });

  test("float echo noise below the tolerance is not a move", () => {
    expect(shouldDispatchWorldCamera(camera([8, -3, 5.0000001]), camera([8, -3, 5]))).toBe(false);
  });

  test("a moved pose or zoom is dispatched", () => {
    expect(shouldDispatchWorldCamera(camera([8, -3, 6]), camera([8, -3, 5]))).toBe(true);
    expect(shouldDispatchWorldCamera(camera([8, -3, 5], 1.5), camera([8, -3, 5]))).toBe(true);
  });

  test("the first camera without any baseline is dispatched", () => {
    expect(shouldDispatchWorldCamera(camera([8, -3, 5]), null)).toBe(true);
    expect(shouldDispatchWorldCamera(camera([8, -3, 5]), undefined)).toBe(true);
  });

  test("a projection change with the same pose is dispatched", () => {
    const base = camera([8, -3, 5]);
    expect(shouldDispatchWorldCamera({ ...base, projectionSpec: { kind: "top" } } as never, base)).toBe(true);
  });
});
