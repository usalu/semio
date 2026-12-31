/** 🔦️ The headlight vectors against three.js's camera basis. */
import { expect, test } from "bun:test";
import { PerspectiveCamera, Vector3 } from "three";
import { WORLD3D_HEADLIGHT_LEAN, world3dHeadlightPosition, type World3dVector } from "../../🔦️headlight/🟦️.ts";
import fixture from "./🔦️headlight.json";

test("the headlight stands behind the camera, leaning up and left, as three.js sees the camera", () => {
  for (const { name, forward, up, position } of fixture.cases) {
    const camera = new PerspectiveCamera();
    camera.up.set(...(up as [number, number, number]));
    camera.lookAt(...(forward as [number, number, number]));
    camera.updateMatrixWorld();
    const [right, raised, back] = [new Vector3(), new Vector3(), new Vector3()];
    camera.matrixWorld.extractBasis(right, raised, back);
    const oracle = back.clone().addScaledVector(right, -WORLD3D_HEADLIGHT_LEAN.left).addScaledVector(raised, WORLD3D_HEADLIGHT_LEAN.up).normalize();
    const own = world3dHeadlightPosition(forward as unknown as World3dVector, up as unknown as World3dVector);
    own.forEach((value, axis) => expect(value, name).toBeCloseTo(position[axis]!, 5));
    own.forEach((value, axis) => expect(value, name).toBeCloseTo(oracle.getComponent(axis), 5));
    expect(new Vector3(...own).dot(new Vector3(...(forward as [number, number, number]))), name).toBeLessThan(-0.5);
  }
});
