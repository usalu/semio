import { expect } from "bun:test";
import type { Group } from "three";
import type { WorldGumballLivePreviewDelta } from "../../🧮️gumball-math/🟦️.ts";

/** 🛝️ Drives the actual detached preview stage through one complete sample. */
export function presentComponentSample(
  preview: { stage(root: Group, delta: WorldGumballLivePreviewDelta | null, pivot: readonly [number, number, number]): Generator<void, boolean, void>; canPresent(): boolean; present(): void },
  root: Group,
  delta: WorldGumballLivePreviewDelta | null,
  pivot: readonly [number, number, number],
): void {
  const operation = preview.stage(root, delta, pivot);
  let result = operation.next();
  while (!result.done) result = operation.next();
  expect(result.value).toBe(true);
  expect(preview.canPresent()).toBe(true);
  preview.present();
}
