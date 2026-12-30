import { expect, test } from "bun:test";
import { PLYLoader } from "three/addons/loaders/PLYLoader.js";
import { parsePlyPointsV1, PLY_POINT_PREVIEW_VERTEX_CAP } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/☁️point-cloud-ply/🟦️.ts";
import { decodePlyPointsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/☁️point-cloud-ply/🧩️decode/🟦️.ts";
import vectors from "./point-cloud-ply-vectors.json";
import prefixVectors from "./point-cloud-ply-prefix-vectors.json";
import vertexListVectors from "./point-cloud-ply-vertex-list-vectors.json";

const bytes = (value: string) => Uint8Array.from(Buffer.from(value, "base64")).buffer;
const ascii = new TextDecoder().decode(bytes(vectors.cases[0]!.bytesBase64));
const buffer = (value: string) => new TextEncoder().encode(value).buffer;

for (const row of vectors.cases) {
  test(`the point worker decodes ${row.format} with the same positions, colors and bounds as Three.js`, async () => {
    const mine = await parsePlyPointsV1(bytes(row.bytesBase64), new AbortController().signal);
    const oracle = new PLYLoader().parse(bytes(row.bytesBase64));
    oracle.computeBoundingBox();
    try {
      expect(mine.positions.length / 3).toBe(vectors.expected.pointCount);
      expect(Array.from(mine.positions)).toEqual(vectors.expected.positions);
      expect(Array.from(mine.positions)).toEqual(Array.from(oracle.getAttribute("position").array));
      expect(Array.from(mine.colors ?? [])).toEqual(vectors.expected.colorsLinear);
      expect(Array.from(mine.colors ?? [])).toEqual(Array.from(oracle.getAttribute("color").array));
      expect(mine.bounds).toEqual(vectors.expected.bounds);
      expect(mine.bounds).toEqual({ min: oracle.boundingBox!.min.toArray(), max: oracle.boundingBox!.max.toArray() });
    } finally { oracle.dispose(); }
  });
}

test("the decoder preserves three points in a PLY carrying trailing face topology", () => {
  const withFace = ascii.replace("end_header\n", "element face 1\nproperty list uchar int vertex_indices\nend_header\n") + "3 0 1 2\n";
  expect(Array.from(decodePlyPointsV1(buffer(withFace)).positions)).toEqual(vectors.expected.positions);
});

test("the point decoder refuses truncated bodies, nonfinite coordinates and unbounded vertex declarations", () => {
  const binary = bytes(vectors.cases[1]!.bytesBase64);
  expect(() => decodePlyPointsV1(binary.slice(0, -3))).toThrow("point data");
  expect(() => decodePlyPointsV1(buffer(ascii.replace("0.0 0.0 0.0", "1e100 0.0 0.0")))).toThrow("point data");
  expect(() => decodePlyPointsV1(buffer(ascii.replace("255 0 0", "256 0 0")))).toThrow("point data");
  expect(() => decodePlyPointsV1(buffer(ascii.replace("255 0 0", "25.5 0 0")))).toThrow("point data");
  expect(() => decodePlyPointsV1(buffer(ascii.replace("element vertex 3", "element vertex " + (PLY_POINT_PREVIEW_VERTEX_CAP + 1))))).toThrow("preview budget");
  expect(() => decodePlyPointsV1(buffer(ascii.replace("float x", "float longitude")))).toThrow("point header");
});

test("aborting a launched point worker settles with its original reason", async () => {
  const owner = new AbortController();
  const reason = new Error("selected point cloud was replaced");
  const pending = parsePlyPointsV1(bytes(vectors.cases[0]!.bytesBase64), owner.signal);
  owner.abort(reason);
  await expect(pending).rejects.toBe(reason);
});


test("elements preceding vertices are skipped in all PLY encodings", () => {
  for (const row of prefixVectors.cases) {
    const source = bytes(row.bytesBase64);
    const result = decodePlyPointsV1(source);
    const oracle = new PLYLoader().parse(source);
    try {
      expect(Array.from(result.positions)).toEqual(prefixVectors.expectedPositions);
      expect(Array.from(result.positions)).toEqual(Array.from(oracle.getAttribute("position").array));
    } finally { oracle.dispose(); }
  }
});

test("prefix list parsing rejects malformed counts and truncated records", () => {
  const source = new TextDecoder().decode(bytes(prefixVectors.cases[0]!.bytesBase64));
  for (const body of ["7 -1 4 5\n8 0\n1 2 3\n-1 0 4\n", "7 256 4 5\n8 0\n1 2 3\n-1 0 4\n", "7 2 4"]) {
    expect(() => decodePlyPointsV1(buffer(source.slice(0, source.indexOf("end_header\n") + 11) + body))).toThrow();
  }
  for (const row of prefixVectors.cases.slice(1)) {
    const data = bytes(row.bytesBase64);
    const body = new TextDecoder().decode(new Uint8Array(data)).indexOf("end_header\n") + 11;
    expect(() => decodePlyPointsV1(data.slice(0, body + 6))).toThrow();
  }
});


test("prefix cursors refuse excessive binary lists and invalid count types", () => {
  for (const row of prefixVectors.cases.slice(1)) {
    const source = bytes(row.bytesBase64);
    const body = new TextDecoder().decode(new Uint8Array(source)).indexOf("end_header\n") + 11;
    new Uint8Array(source)[body + 4] = 255;
    expect(() => decodePlyPointsV1(source)).toThrow("point data");
  }
  const source = new TextDecoder().decode(bytes(prefixVectors.cases[0]!.bytesBase64));
  expect(() => decodePlyPointsV1(buffer(source.replace("property list uchar short", "property list float short")))).toThrow("point header");
  expect(() => decodePlyPointsV1(buffer(source.replace("element edge 2", "element edge 999999999")))).toThrow("point data");
});


test("vertex list attributes are skipped around position and color fields in all PLY encodings", () => {
  for (const row of vertexListVectors.cases) {
    const source = bytes(row.bytesBase64);
    const result = decodePlyPointsV1(source);
    const oracle = new PLYLoader().parse(source);
    try {
      expect(Array.from(result.positions)).toEqual(vertexListVectors.expectedPositions);
      expect(Array.from(result.positions)).toEqual(Array.from(oracle.getAttribute("position").array));
      expect(Array.from(result.colors ?? [])).toEqual(vertexListVectors.expectedColors);
      expect(Array.from(result.colors ?? [])).toEqual(Array.from(oracle.getAttribute("color").array));
    } finally { oracle.dispose(); }
  }
});

test("vertex lists reject invalid counts, truncated items and nonscalar position fields", () => {
  const source = new TextDecoder().decode(bytes(vertexListVectors.cases[0]!.bytesBase64));
  const body = source.indexOf("end_header\n") + 11;
  for (const replacement of ["-1", "256", "999999999", "2.5", "1".repeat(129)]) {
    expect(() => decodePlyPointsV1(buffer(source.slice(0, body) + replacement + source.slice(body + 1)))).toThrow();
  }
  expect(() => decodePlyPointsV1(buffer(source.slice(0, body) + "2 4"))).toThrow();
  expect(() => decodePlyPointsV1(buffer(source.replace("property float x", "property list uchar float x")))).toThrow("point header");
  expect(() => decodePlyPointsV1(buffer(source.replace("list uchar short weights", "list float short weights")))).toThrow("point header");
  for (const row of vertexListVectors.cases.slice(1)) {
    const data = bytes(row.bytesBase64);
    const body = new TextDecoder().decode(new Uint8Array(data)).indexOf("end_header\n") + 11;
    expect(() => decodePlyPointsV1(data.slice(0, body + 3))).toThrow();
    new Uint8Array(data)[body] = 255;
    expect(() => decodePlyPointsV1(data)).toThrow();
  }
});


test("prefix and vertex lists share bounded cursor state", () => {
  const source = new TextDecoder().decode(bytes(vertexListVectors.cases[0]!.bytesBase64));
  const withPrefix = source.replace("element vertex 2\n", "element edge 1\nproperty list uchar int endpoints\nelement vertex 2\n").replace("end_header\n", "end_header\n2 8 9\n");
  expect(Array.from(decodePlyPointsV1(buffer(withPrefix)).positions)).toEqual(vertexListVectors.expectedPositions);
  const oracle = new PLYLoader().parse(buffer(withPrefix));
  try { expect(Array.from(oracle.getAttribute("position").array)).toEqual(vertexListVectors.expectedPositions); } finally { oracle.dispose(); }
  expect(() => decodePlyPointsV1(buffer(source.replace("2 4 -5 1", "2 " + "9".repeat(129) + " -5 1")))).toThrow("point data");
  expect(() => decodePlyPointsV1(buffer(source.replace("property uchar red", "property list uchar uchar red")))).toThrow("point header");
  for (const row of vertexListVectors.cases.slice(1)) {
    const original = bytes(row.bytesBase64);
    const marker = new TextDecoder().decode(new Uint8Array(original)).indexOf("end_header\n") + 11;
    const header = new TextDecoder().decode(new Uint8Array(original, 0, marker)).replace("list uchar short weights", "list char short weights");
    const headerBytes = new TextEncoder().encode(header);
    const data = new Uint8Array(headerBytes.length + original.byteLength - marker);
    data.set(headerBytes); data.set(new Uint8Array(original, marker), headerBytes.length); data[headerBytes.length] = 255;
    expect(() => decodePlyPointsV1(data.buffer)).toThrow("point data");
  }
});
