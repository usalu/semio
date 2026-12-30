/** 🖼️ Confirms the recovered picture request resolves on the renderer port with native size admission. */
import assert from "node:assert/strict";
import { WorldPictureRequest } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️picture/🟦️.tsx";
import { parseWorldPictureRequest, worldPictureSize } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️picture/🟦️.ts";

assert.equal(typeof WorldPictureRequest, "function");
assert.equal(parseWorldPictureRequest({ pictureRequest: { id: "" } }), null);
const picture = parseWorldPictureRequest({ pictureRequest: { id: 4, width: 12000, transparent: true, filename: "Study:Floor.png" } });
assert.deepEqual(picture, { id: "4", width: 12000, height: null, transparent: true, filename: "Study-Floor.png" });
assert.deepEqual(worldPictureSize(picture!, 1600, 900), [8192, 4608]);
console.log("World picture module resolves, preserves the aspect, and enforces the pixel ceiling.");
