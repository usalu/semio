import Ajv from "ajv";
import { expect, test } from "bun:test";
import { PerspectiveCamera } from "three";
import { setWorldCameraOwned, worldCameraOwned } from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

test("file camera ownership follows the neutral claim and release cases", () => {
  const validate = new Ajv().compile(schema);
  expect(validate(fixture)).toBe(true);
  const camera = new PerspectiveCamera();
  camera.userData.retained = 42;
  expect(worldCameraOwned(camera)).toBe(false);

  for (const { owned, marker } of fixture.cases) {
    setWorldCameraOwned(camera, owned);
    expect(worldCameraOwned(camera)).toBe(owned);
    expect(camera.userData).toEqual(marker === null ? { retained: 42 } : { retained: 42, world3dCameraOwned: marker });
  }
});
