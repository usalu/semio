/** 🎥️ The camera pose the web host sends is the wire shape the Block 3D bridge reads in its Rust law over the same fixture. */
import { expect, test } from "bun:test";
import { worldCameraSetCameraDispatchArgs } from "../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔭️scene-schema/🟦️.ts";
import law from "../🧫️fixtures/🎥️set-camera-wire.json" with { type: "json" };

test("the host sends the kept camera under camera", () => {
  expect(JSON.parse(JSON.stringify(worldCameraSetCameraDispatchArgs(law.windowId, law.camera as never)))).toEqual(law.args);
});
