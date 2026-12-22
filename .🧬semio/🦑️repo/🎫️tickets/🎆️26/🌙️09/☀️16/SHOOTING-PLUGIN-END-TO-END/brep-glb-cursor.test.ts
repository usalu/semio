import { expect,test } from "bun:test";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { readFile } from "node:fs/promises";

test("streamed BRep GLBs are accepted by Three.js and preserve payload", async () => {
  const expected=await readFile("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/💾️binary/🧊️stream/🧪️tests/🧫️brep/🔣️.json");
  for(const name of ["brep.glb","brep-uv.glb"]) {
    const bytes=await readFile(new URL("./🗑️generated/"+name,import.meta.url));
    const data=bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength);
    const loaded=await new GLTFLoader().parseAsync(data,"");
    expect(loaded.scene.children.length).toBe(1);
    const jsonLength=bytes.readUInt32LE(12);const doc=JSON.parse(bytes.subarray(20,20+jsonLength).toString());
    expect(doc.extensionsUsed).toEqual(["SEMIO_brep"]);
    const view=doc.bufferViews[doc.extensions.SEMIO_brep.bufferView];
    expect(bytes.subarray(20+jsonLength+8+view.byteOffset,20+jsonLength+8+view.byteOffset+view.byteLength)).toEqual(expected);
    expect(view.byteOffset%4).toBe(0);
    expect(bytes.length).toBe(bytes.readUInt32LE(8));
  }
});
