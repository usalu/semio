import assert from "node:assert/strict";
import { createWgpuPickedFiles, WGPU_PICKED_FILE_CAPACITY } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🛬️picked-files/🟦️.ts";
import fixture from "./wgpu-picked-file-route-custody.json" with { type: "json" };

const { limit, payload, overflow, availableAfterRelease } = fixture.capacityAdmission;
assert.equal(limit, WGPU_PICKED_FILE_CAPACITY);
const files = createWgpuPickedFiles();
const original = new File([payload], "original.png", { type: "image/png" });
const first = files.hold(original);
for (let index = 1; index < limit; index += 1) files.hold(new File([], "queued.png"));
assert.throws(() => files.hold(new File([], "overflow.png")), new RegExp(overflow));
assert.deepEqual(Buffer.from(await files.read(first.token, 0, original.size)), Buffer.from(await original.arrayBuffer()));
files.release(first.token);
assert.equal(files.hold(new File([], "next.png")).token, availableAfterRelease);
await assert.rejects(files.read(first.token, 0, 1), /unknown-token/);
console.log("Full admission preserved the first original and minted a fresh token only after release.");
