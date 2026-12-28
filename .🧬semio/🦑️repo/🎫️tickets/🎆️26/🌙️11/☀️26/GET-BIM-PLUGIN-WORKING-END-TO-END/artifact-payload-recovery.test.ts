import { expect, test } from "bun:test";
import { gzipSync, gunzipSync } from "node:zlib";
import { inputStoreV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/♻️input-store/🟦️.ts";
import { wasmShapingArgumentsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/♻️reuse/🟦️.ts";
import { compilePublishedCoreModuleV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🗜️payload/🟦️.ts";

test("isolated restored source contracts", async () => {
  expect(inputStoreV1("workspace")).toContain("inputs");
  expect(wasmShapingArgumentsV1(["--target-dir", "lane", "--release", "--config=build.target-dir=other"])).toEqual(["--release"]);
  const plain = Uint8Array.from([0,97,115,109,1,0,0,0]);
  const zipped = gzipSync(plain); expect(gunzipSync(zipped)).toEqual(Buffer.from(plain));
  for (const body of [plain, zipped]) {
    const stream = new ReadableStream({ start(c) { c.enqueue(body.subarray(0,1)); c.enqueue(body.subarray(1)); c.close(); } });
    const module = await compilePublishedCoreModuleV1(new Response(stream), "fixture", undefined, input => input);
    expect(WebAssembly.Module.exports(module)).toEqual([]);
  }
});
