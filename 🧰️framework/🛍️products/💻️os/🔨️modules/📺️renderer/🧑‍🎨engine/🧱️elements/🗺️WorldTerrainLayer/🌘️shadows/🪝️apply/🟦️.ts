/** 🌘️ Darkens the vertex colours of the grid tiles that lie in shadow, a few milliseconds at a time; a new sun, grid or quality abandons the running sweep. */
import { BufferAttribute, type BufferGeometry } from "@semio-tech/ui-react";
import { useEffect } from "../../../⚛️react-port/🟦️.ts";
import type { TerrainSun } from "../../../../../../../../../🔨️modules/🗺️surface/🏔️terrain/🎨️display/🟦️.ts";
import { createTerrainShadowSweep, TERRAIN_SHADOW_FACTOR } from "../🟦️.ts";

const SLICE_MILLISECONDS = 8;

/** ⚪️ Every tile carries white vertex colours, so one material serves shaded and unshaded tiles. */
export function attachTerrainLight(geometry: BufferGeometry): void {
  geometry.setAttribute("color", new BufferAttribute(new Float32Array(geometry.getAttribute("position").count * 3).fill(1), 3));
}

export function useTerrainShadows(geometries: ReadonlyMap<string, BufferGeometry>, { dimensions, exaggeration, sun, invalidate }: {
  readonly dimensions: readonly [number, number] | undefined;
  readonly exaggeration: number;
  readonly sun: TerrainSun | undefined;
  readonly invalidate: () => void;
}): void {
  useEffect(() => {
    if (!dimensions || !sun) return undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const tiles = [...geometries.values()].filter((geometry) => geometry.getAttribute("position").count === dimensions[0] * dimensions[1]);
    const run = (at: number): void => {
      const geometry = tiles[at];
      if (!geometry) return;
      const sweep = createTerrainShadowSweep({ positions: geometry.getAttribute("position").array, indices: geometry.getIndex()!.array, dimensions, exaggeration, sun });
      const colour = geometry.getAttribute("color") as BufferAttribute;
      let painted = 0;
      const slice = (): void => {
        const deadline = performance.now() + SLICE_MILLISECONDS;
        const finished = sweep.step(() => performance.now() >= deadline);
        for (let vertex = painted * dimensions[0]; vertex < sweep.done * dimensions[0]; vertex += 1) {
          const value = sweep.lit[vertex] ? 1 : TERRAIN_SHADOW_FACTOR;
          colour.setXYZ(vertex, value, value, value);
        }
        painted = sweep.done;
        colour.needsUpdate = true;
        invalidate();
        if (finished) run(at + 1);
        else timer = setTimeout(slice, 0);
      };
      timer = setTimeout(slice, 0);
    };
    run(0);
    return () => clearTimeout(timer);
  }, [geometries, dimensions, exaggeration, sun?.azimuthDegrees, sun?.altitudeDegrees, invalidate]);

  useEffect(() => {
    if (sun) return;
    for (const geometry of geometries.values()) {
      const colour = geometry.getAttribute("color") as BufferAttribute | undefined;
      if (!colour) continue;
      (colour.array as Float32Array).fill(1);
      colour.needsUpdate = true;
    }
    invalidate();
  }, [geometries, sun, invalidate]);
}
