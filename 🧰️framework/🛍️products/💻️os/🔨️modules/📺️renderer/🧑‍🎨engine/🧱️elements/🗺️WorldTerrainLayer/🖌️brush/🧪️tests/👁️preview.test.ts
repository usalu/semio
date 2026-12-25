/** 🧪️ Checks that the live stroke preview moves the grid mesh and puts it back. */
import { BufferAttribute, BufferGeometry } from "three";
import { describe, expect, it, vi } from "vitest";
import { TerrainStrokeView } from "../👁️preview.ts";

const grid = JSON.stringify({ bounds: [0, 0, 1, 1], rowsMillimetres: [[0, 0, 0], [0, 0, 0], [0, 0, 1000]] });

function mesh(): BufferGeometry {
  const geometry = new BufferGeometry();
  const positions = [2, 1, 0].flatMap((north) => [0, 1, 2].flatMap((east) => [east * 10, north * 10, north === 2 && east === 2 ? 2 : 0]));
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(positions), 3));
  geometry.setAttribute("normal", new BufferAttribute(new Float32Array(27).fill(0).map((_, index) => (index % 3 === 2 ? 1 : 0)), 3));
  geometry.setAttribute("ramp-elevation", new BufferAttribute(new Float32Array(18), 2));
  geometry.setIndex([0, 1, 2, 3, 4, 5, 6, 7, 8]);
  return geometry;
}

const heights = (geometry: BufferGeometry) => Array.from({ length: 9 }, (_, vertex) => geometry.getAttribute("position").getZ(vertex));
const brush = { operation: "raise-lower", radius: 0, value: 5 };

describe("terrain stroke view", () => {
  it("shows the stroke, restores a cancelled one and holds a released one until its grid arrives", () => {
    vi.useFakeTimers();
    const view = new TerrainStrokeView();
    const geometry = mesh();
    const before = heights(geometry);
    view.begin(grid, brush, 2, geometry, [0, 0]);
    expect(view.follow([[0, 0]])).toBe(true);
    expect(heights(geometry)[6]).toBe(10);
    expect(view.follow([[0, 0]])).toBe(false);
    view.follow([[0, 0], [1, 0]]);
    expect(heights(geometry)[7]).toBe(10);
    expect(geometry.getAttribute("normal").getX(8)).toBeGreaterThan(0);
    view.end(false);
    expect(heights(geometry)).toEqual(before);
    view.begin(grid, brush, 2, geometry, [0, 0]);
    view.follow([[0, 0]]);
    view.end(true);
    view.begin(grid, brush, 2, geometry, [0, 0]);
    view.follow([[0, 0]]);
    expect(heights(geometry)[6]).toBe(20);
    view.end(false);
    expect(heights(geometry)[6]).toBe(10);
    vi.runAllTimers();
    expect(heights(geometry)).toEqual(before);
    vi.useRealTimers();
  });
});
