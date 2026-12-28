import { blake3 } from "@noble/hashes/blake3.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { readFileSync, writeFileSync } from "node:fs";

const fixturePath = "✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🧊️mesh-reference/🧪️tests/🔣️normalized-glb.json";
const fixture = JSON.parse(readFileSync(fixturePath, "utf8"));
const small = Uint8Array.from(Buffer.from(fixture.payload.split(",")[1], "base64"));
const payloadBytes = 900_004;
const large = new Uint8Array(small.byteLength + 8 + payloadBytes);
large.set(small);
const view = new DataView(large.buffer);
view.setUint32(8, large.byteLength, true);
view.setUint32(small.byteLength, payloadBytes, true);
large.set(new TextEncoder().encode("XTRA"), small.byteLength + 4);
for (let index = 0; index < payloadBytes; index += 1) large[small.length + 8 + index] = index % 251;

function reference(bytes: Uint8Array): string {
  const links: Uint8Array[] = [];
  for (let at = 0; at < bytes.length; at += 65_536) links.push(blake3(bytes.subarray(at, at + 65_536)));
  const hash = links.length === 1 ? links[0]! : blake3(Buffer.concat(links));
  return `semio-blob:${Buffer.from(hash).toString("hex")}:${bytes.length}b`;
}

const expected = { reference: reference(small), large: { payloadBytes, reference: reference(large) } };
for (const bytes of [small, large]) {
  const document = await new GLTFLoader().parseAsync(bytes.buffer, "");
  const mesh = document.scene.children[0] as unknown as { geometry: { attributes: { position: { array: ArrayLike<number> } } } };
  if (Array.from(mesh.geometry.attributes.position.array).join(",") !== "0,0,0,1,0,0,0,1,0") throw new Error("GLB positions differ");
}
if (process.argv.includes("--initialize-fixture")) writeFileSync(fixturePath, JSON.stringify({ ...fixture, ...expected }, null, 2) + "\n");
else if (fixture.reference !== expected.reference || JSON.stringify(fixture.large) !== JSON.stringify(expected.large)) throw new Error("reference fixture differs");
console.log(expected);
