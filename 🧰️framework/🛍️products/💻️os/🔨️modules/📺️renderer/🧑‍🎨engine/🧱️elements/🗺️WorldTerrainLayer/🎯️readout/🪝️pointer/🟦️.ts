/** 🖱️ Follows the pointer on the element r3f receives events on (a canvas with an event source has `pointer-events: none`), so reading the terrain never takes an event from the objects in it; a finger reads where it taps. */
import { sceneHostPort } from "@semio-tech/ui-react";
import { useEffect } from "../../../⚛️react-port/🟦️.ts";
import type { TerrainMeasureGrid, TerrainMeasurePoint } from "../../📏️measure/🟦️.ts";
import { TerrainMeasurePress } from "../../📏️measure/🗂️store/🟦️.ts";
import { createTerrainFrameLatch, terrainReadoutAt, type TerrainReadoutStore } from "../🟦️.ts";

type Vector = { toArray(): [number, number, number] };

export function useTerrainReadout(store: TerrainReadoutStore | undefined, grid: TerrainMeasureGrid | null, pick: (origin: readonly number[], direction: readonly number[]) => TerrainMeasurePoint | undefined): void {
  const canvas = sceneHostPort.fiber.useThree((state) => state.gl.domElement);
  const target = sceneHostPort.fiber.useThree((state) => (state.events?.connected as HTMLElement | undefined) ?? state.gl.domElement);
  const camera = sceneHostPort.fiber.useThree((state) => state.camera);
  const raycaster = sceneHostPort.fiber.useThree((state) => state.raycaster);

  useEffect(() => {
    if (!store || !grid) return undefined;
    const latch = createTerrainFrameLatch();
    const taps = new TerrainMeasurePress();
    const read = (x: number, y: number) => latch.run(() => {
      const box = canvas.getBoundingClientRect();
      if (!(box.width > 0 && box.height > 0)) return store.publish(null);
      raycaster.setFromCamera({ x: (x - box.left) / box.width * 2 - 1, y: 1 - (y - box.top) / box.height * 2 } as never, camera);
      const ray = raycaster.ray as unknown as { readonly origin: Vector; readonly direction: Vector };
      const point = pick(ray.origin.toArray(), ray.direction.toArray());
      store.publish(point ? terrainReadoutAt(grid, point) : null);
    });
    const hide = () => {
      latch.drop();
      store.publish(null);
    };
    const move = (event: PointerEvent) => { if (event.pointerType !== "touch") read(event.clientX, event.clientY); };
    const leave = (event: PointerEvent) => { if (event.pointerType !== "touch") hide(); };
    const down = (event: PointerEvent) => taps.begin(event.pointerId, event.clientX, event.clientY, event.isPrimary !== false, event.pointerType);
    const up = (event: PointerEvent) => { if (taps.finish(event.pointerId, event.clientX, event.clientY) && event.pointerType === "touch") read(event.clientX, event.clientY); };
    const cancel = (event: PointerEvent) => taps.cancel(event.pointerId);
    const listeners = [["pointermove", move], ["pointerleave", leave], ["pointerdown", down], ["pointerup", up], ["pointercancel", cancel]] as const;
    for (const [type, listener] of listeners) target.addEventListener(type, listener);
    return () => {
      for (const [type, listener] of listeners) target.removeEventListener(type, listener);
      hide();
    };
  }, [store, grid, canvas, target, camera, raycaster, pick]);
}
