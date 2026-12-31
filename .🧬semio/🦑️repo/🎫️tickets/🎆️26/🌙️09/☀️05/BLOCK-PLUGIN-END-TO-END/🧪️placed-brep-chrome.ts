import { SphereGeometry } from "three";
import assert from "node:assert/strict";
import { chromium } from "playwright";

function glb(positions: number[], indices: number[][], edges?: object | Uint8Array, layer?: string, color?: [number, number, number, number], topology?: object): Buffer {
  const binary: Buffer[] = [Buffer.from(Float32Array.from(positions).buffer), ...indices.map((list) => Buffer.from(Uint32Array.from(list).buffer))];
  const extensions: Record<string, { bufferView: number }> = {};
  if (edges) {
    extensions.SEMIO_brep = { bufferView: binary.length };
    binary.push(edges instanceof Uint8Array ? Buffer.from(edges) : Buffer.from(JSON.stringify(edges)));
  }
  if (topology) {
    extensions.SEMIO_brep_topology = { bufferView: binary.length };
    binary.push(Buffer.from(JSON.stringify(topology)));
  }
  const limits = (which: typeof Math.min) => [0, 1, 2].map((axis) => which(...positions.filter((_, position) => position % 3 === axis)));
  const offsets = binary.map((_, index) => binary.slice(0, index).reduce((sum, part) => sum + part.length, 0));
  const length = binary.reduce((sum, part) => sum + part.length, 0);
  const json = {
    asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0, name: "part", extras: layer ? { layer } : undefined }],
    meshes: [{ primitives: indices.map((_, index) => ({ attributes: { POSITION: 0 }, indices: index + 1, ...(color ? { material: 0 } : {}) })) }],
    ...(color ? { materials: [{ pbrMetallicRoughness: { baseColorFactor: color, metallicFactor: 0 } }] } : {}),
    buffers: [{ byteLength: length }],
    bufferViews: binary.map((part, index) => ({ buffer: 0, byteOffset: offsets[index], byteLength: part.length })),
    accessors: [
      { bufferView: 0, componentType: 5126, count: positions.length / 3, type: "VEC3", min: limits(Math.min), max: limits(Math.max) },
      ...indices.map((list, index) => ({ bufferView: index + 1, componentType: 5125, count: list.length, type: "SCALAR" })),
    ],
    ...(Object.keys(extensions).length ? { extensionsUsed: Object.keys(extensions), extensions } : {}),
  };
  const pad = (bytes: Buffer, fill: number) => Buffer.concat([bytes, Buffer.alloc((4 - (bytes.length % 4)) % 4, fill)]);
  const text = pad(Buffer.from(JSON.stringify(json)), 0x20), data = pad(Buffer.concat(binary), 0);
  const header = (words: number[]) => Buffer.from(Uint32Array.from(words).buffer);
  return Buffer.concat([header([0x46546c67, 2, 28 + text.length + data.length, text.length, 0x4e4f534a]), text, header([data.length, 0x004e4942]), data]);
}

async function nativeBrepCarrier(): Promise<Buffer> {
  const packed = Buffer.from(await Bun.file(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio", import.meta.url)).arrayBuffer());
  const sourceId = Buffer.from("source-cube");
  const header = Buffer.alloc(13);
  header.write("SBRP");
  header.set([1, 2, 2], 4);
  header.writeUInt16LE(sourceId.byteLength, 7);
  header.writeUInt32LE(packed.byteLength, 9);
  return Buffer.concat([header, sourceId, packed]);
}

const carrier = await nativeBrepCarrier();
const topology = { version: 1, edges: [{ id: "base", curve: { kind: "line", origin: [-3, -2, 0], direction: [6, 0, 0], range: [0, 1] }, layer: "Placed trim" }] };
const input = glb([-3, -2, 0, 3, -2, 0, 0, 2, 0], [[0, 1, 2]], carrier, undefined, undefined, topology);

const sphere = new SphereGeometry(1, 16, 12);
const sphereTopology = await Bun.file(new URL("../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json", import.meta.url)).json();
const sphereBytes = glb(Array.from(sphere.getAttribute("position").array), [Array.from(sphere.index!.array)], sphereTopology);
sphere.dispose();

const verifyNative = process.argv.includes("--verify-native");
const dual = verifyNative ? Buffer.from(await Bun.file(new URL("./🗑️generated/tetra-linework.glb", import.meta.url)).arrayBuffer()) : undefined;
function withoutDrawingTopology(bytes: Buffer): Buffer {
  const length = bytes.readUInt32LE(12);
  const document = JSON.parse(bytes.toString("utf8", 20, 20 + length));
  delete document.extensions.SEMIO_brep_topology;
  document.extensionsUsed = document.extensionsUsed.filter((name: string) => name !== "SEMIO_brep_topology");
  const text = Buffer.from(JSON.stringify(document));
  const padded = Buffer.concat([text, Buffer.alloc((4 - text.length % 4) % 4, 0x20)]);
  const binary = bytes.subarray(20 + length);
  const header = Buffer.from(bytes.subarray(0, 20));
  header.writeUInt32LE(header.length + padded.length + binary.length, 8);
  header.writeUInt32LE(padded.length, 12);
  return Buffer.concat([header, padded, binary]);
}
const sourceOnly = dual && withoutDrawingTopology(dual);
const build = await Bun.build({
  entrypoints: [new URL("./🧪️placed-brep-browser-fixture.ts", import.meta.url).pathname].map(decodeURIComponent),
  target: "browser", format: "esm", external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"],
  plugins: [{ name: "test-entrypoints", setup(build) {
    build.onResolve({ filter: /\/🧪️tests\// }, ({ path }) => ({ path, external: true }));
  } }],
  define: { "process.env.NODE_ENV": JSON.stringify("production") },
});
assert.ok(build.success, build.logs.join("\n"));
const module = await build.outputs[0]!.text();
const browser = await chromium.launch({ channel: "chrome", args: ["--renderer-process-limit=1"] });
try {
  const page = await browser.newPage();
  const origin = "http://127.0.0.1:19747";
  await page.route(origin + "/**", route => {
    const path = new URL(route.request().url()).pathname;
    if (path === "/proof.js") return route.fulfill({ contentType: "text/javascript", body: module });
    if (path === "/native-dual.glb" && dual) return route.fulfill({ contentType: "model/gltf-binary", body: dual });
    if (path === "/native-source.glb" && sourceOnly) return route.fulfill({ contentType: "model/gltf-binary", body: sourceOnly });
    if (path === "/sphere.glb") return route.fulfill({ contentType: "model/gltf-binary", body: sphereBytes });
    if (path === "/source.glb") return route.fulfill({ contentType: "model/gltf-binary", body: input });
    return route.fulfill({ contentType: "text/html", body: "<!doctype html><title>Placed BRep drawing</title>" });
  });
  await page.goto(origin);
  const proof = await page.evaluate(async () => {
    const { provePlacedBrep } = await import("/proof.js");
    return provePlacedBrep(await (await fetch("/source.glb")).arrayBuffer());
  });
  assert.equal(proof.direct.join("").match(/M/g)?.length, 2);
  assert.deepEqual(proof.exported, proof.direct);
  assert.equal(proof.exact, true);
  assert.equal(proof.width, 240);
  const cavity = await page.evaluate(async () => {
    const { proveCavity } = await import("/proof.js");
    const asset = location.origin + "/sphere.glb";
    return { enclosed: await proveCavity(asset), mixed: await proveCavity(asset, true) };
  });
  assert.deepEqual(cavity, { enclosed: { loops: 3, matched: true }, mixed: { loops: 2, matched: true } });
  const native = verifyNative ? await page.evaluate(async () => {
    const { proveNativeAttachments } = await import("/proof.js");
    return proveNativeAttachments(location.origin + "/native-dual.glb", location.origin + "/native-source.glb");
  }) : undefined;
  if (verifyNative) assert.deepEqual(native, { exact: true, lineworkChanged: true });
  console.log(JSON.stringify({ ...proof, cavity, native }));
} finally {
  await browser.close();
}
