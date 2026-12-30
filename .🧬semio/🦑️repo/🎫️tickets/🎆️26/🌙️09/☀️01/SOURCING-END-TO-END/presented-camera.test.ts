import { expect, test } from "bun:test";
import cases from "./presented-camera-cases.json" with { type: "json" };
import { createPresentedCameraV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/📷️capture-contract/🟦️.ts";

test("only the last rendered camera can be read, until retirement", () => {
  const camera = {}, other = {}, presented = createPresentedCameraV1<typeof cases.before>((a,b) => JSON.stringify(a) === JSON.stringify(b));
  expect(presented.read(cases.scope, camera, cases.before)).toBeNull();
  presented.presented(cases.scope, camera, cases.before);
  expect(presented.read(cases.scope, camera, cases.before)).toEqual(cases.before);
  expect(presented.read(cases.scope, camera, cases.after)).toBeNull();
  expect(presented.read(cases.otherScope, camera, cases.before)).toBeNull();
  expect(presented.read(cases.scope, other, cases.before)).toBeNull();
  presented.presented(cases.scope, camera, cases.after);
  expect(presented.read(cases.scope, camera, cases.after)).toEqual(cases.after);
  expect(presented.read(cases.scope, camera, cases.zoomed)).toBeNull();
  presented.retire();
  expect(presented.read(cases.scope, camera, cases.after)).toBeNull();
});
