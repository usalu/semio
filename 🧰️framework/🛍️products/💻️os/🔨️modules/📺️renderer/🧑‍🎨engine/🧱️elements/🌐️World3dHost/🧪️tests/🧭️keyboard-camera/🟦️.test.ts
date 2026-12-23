/** 🧭️ The keyboard camera on the fixture the wgpu world's intents read too, with three.js spherical coordinates as the oracle. */
import { expect, test } from "bun:test";
import { Spherical, Vector3 } from "three";
import { worldKeyboardCameraV1, worldKeyboardNavigationV1 } from "../../⌨️keyboard/🟦️.ts";
import fixture from "../../🧫️fixtures/🧭️keyboard-camera.json";

const camera = fixture.camera as unknown as { position: [number, number, number]; target: [number, number, number] };

test("arrows orbit and pan, plus and minus zoom", () => {
  const start = new Spherical().setFromVector3(new Vector3(4, 3, 0));
  for (const move of fixture.moves) {
    const next = worldKeyboardCameraV1(camera, move.key, move.shift)!;
    move.target.forEach((value, at) => expect(next.target[at]!).toBeCloseTo(value, 9));
    const offset = new Vector3(...next.position).sub(new Vector3(...next.target));
    const oracle = new Vector3().setFromSpherical(new Spherical(move.distance, start.phi - (move.pitch * Math.PI) / 180, 0));
    const yaw = (move.yaw * Math.PI) / 180;
    const horizontal = oracle.z;
    expect(offset.x).toBeCloseTo(horizontal * Math.cos(yaw), 9);
    expect(offset.y).toBeCloseTo(horizontal * Math.sin(yaw), 9);
    expect(offset.z).toBeCloseTo(oracle.y, 9);
  }
});

test("other keys are left to the application", () => {
  for (const key of fixture.ignored) expect(worldKeyboardNavigationV1(key, false)).toBeNull();
});
