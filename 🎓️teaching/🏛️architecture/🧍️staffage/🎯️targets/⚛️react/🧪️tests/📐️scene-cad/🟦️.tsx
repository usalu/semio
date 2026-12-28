import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Vector2 } from "three";
import { describe, expect, it } from "vitest";
import { configureDwg, writeDwg, writeDxf } from "@teaching/staffage";
import { TRACK_DEFAULTS } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { cadPoint, playgroundCadScene } from "../../🔨️modules/🧪️playground/📤️export/📐️cad/🟦️.ts";
import { sampleFigure } from "../🧰️support/🧰️.ts";

const placement = { ...TRACK_DEFAULTS, id: "one", asset: sampleFigure.id, xM: 1, zM: 0, yawDeg: 90, pick: { kind: "clip" as const, clip: "walk" }, offsetS: 0, mirrored: true, path: [{ xM: 5, zM: 0 }], durationS: 4 };
const job = { placements: [placement], assets: new Map([[sampleFigure.id, sampleFigure]]), scale: 100, view: "light-line" as const, viewpoint: "plan" as const, background: "paper" as const, lengthM: 10, depthM: 4, language: "en" as const, timeS: 2, timelineS: 4, title: "Playground" };

describe("planar CAD scene", () => {
  it("agrees with Three.js on rotated and mirrored metre coordinates", () => {
    const part = { xM: 3, liftM: 1, rootM: 0.5, yawDeg: 60, mirrored: true };
    const actual = cadPoint({ x: 2, y: 1 }, part, "plan");
    const reference = new Vector2(1.5, -1).rotateAround(new Vector2(), Math.PI / 3).add(new Vector2(3, 1));
    expect(actual.x).toBeCloseTo(reference.x, 10);
    expect(actual.y).toBeCloseTo(reference.y, 10);
  });
  it("evaluates the current playhead and emits real DXF and DWG", async () => {
    const scene = await playgroundCadScene(job);
    expect(scene.units).toBe("m");
    expect(scene.timeS).toBe(2);
    expect(scene.layers.some((layer) => layer.polylines.length > 0)).toBe(true);
    const other = await playgroundCadScene({ ...job, timeS: 0 });
    expect(scene.layers).not.toEqual(other.layers);
    const dxf = writeDxf(scene);
    expect(dxf).toContain("$INSUNITS\n 70\n6");
    expect(dxf).toContain("LWPOLYLINE");
    const bytes = readFileSync(resolve(import.meta.dirname, "../../../../🔨️modules/📤️export/🖊️dwg/staffage_dwg.wasm"));
    configureDwg({ wasm: bytes });
    try { expect(new TextDecoder().decode((await writeDwg(scene)).slice(0, 6))).toBe("AC1024"); }
    finally { configureDwg({}); }
  });
  it("refuses thermal fields rather than silently dropping their colours", async () => {
    await expect(playgroundCadScene({ ...job, view: "thermal" })).rejects.toThrow("Thermal colour fields");
  });
  it("stops before evaluating an aborted request", async () => {
    const controller = new AbortController(); controller.abort();
    await expect(playgroundCadScene(job, { signal: controller.signal })).rejects.toMatchObject({ name: "AbortError" });
  });
});
