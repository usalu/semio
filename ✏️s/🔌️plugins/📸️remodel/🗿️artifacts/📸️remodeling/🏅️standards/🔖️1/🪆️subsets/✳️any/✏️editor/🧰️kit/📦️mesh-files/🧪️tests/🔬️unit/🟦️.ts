/** 🔮️ Third-party oracle: three.js loaders, fflate and jsdom read the golden files the Rust writer must reproduce. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { unzipSync, strFromU8 } from "fflate";
import { JSDOM } from "jsdom";
import { type BufferGeometry, Color, type Mesh, type MeshStandardMaterial, type Object3D, SRGBColorSpace } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { MTLLoader } from "three/examples/jsm/loaders/MTLLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { PLYLoader } from "three/examples/jsm/loaders/PLYLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { ThreeMFLoader } from "three/examples/jsm/loaders/3MFLoader.js";

const XmlParser = new JSDOM("").window.DOMParser;

/** 🩹️ jsdom matches type selectors against qualified names, browsers against local names: drop the prefix only for three.js. */
globalThis.DOMParser = class extends XmlParser {
  override parseFromString(text: string, type: DOMParserSupportedType): Document {
    return super.parseFromString(text.replace(/<(\/?)m:/g, "<$1"), type);
  }
};

/** 🖼️ Bun decodes no images: hand GLTFLoader the embedded bytes themselves, so the test can compare them. */
Object.assign(globalThis, { self: globalThis, createImageBitmap: async (blob: Blob) => ({ width: 1, height: 1, bytes: new Uint8Array(await blob.arrayBuffer()), close() {} }) });

const read = (name: string) => readFileSync(fileURLToPath(new URL(`../🧫️fixtures/${name}`, import.meta.url)), "utf8");
const fixture = JSON.parse(read("🔣️.json"));
const golden = (name: string) => new Uint8Array(Buffer.from(read(`📦️${name}.b64`).trim(), "base64"));
const buffer = (bytes: Uint8Array) => bytes.slice().buffer as ArrayBuffer;
const expected = (name: string) => fixture.cases.find((entry: { name: string }) => entry.name === name).expected;

/** 🗜️ Entry names and contents, with every stored CRC checked against Bun's. */
function unzip(bytes: Uint8Array) {
  const files = unzipSync(bytes);
  const view = new DataView(buffer(bytes));
  let at = view.getUint32(bytes.length - 6, true);
  for (let index = 0; index < view.getUint16(bytes.length - 12, true); index++) {
    const name = strFromU8(bytes.subarray(at + 46, at + 46 + view.getUint16(at + 28, true)));
    expect(view.getUint32(at + 16, true)).toBe(Bun.hash.crc32(files[name]!));
    expect(view.getUint32(view.getUint32(at + 42, true) + 14, true)).toBe(view.getUint32(at + 16, true));
    at += 46 + name.length;
  }
  return files;
}

function meshes(root: Object3D): Mesh[] {
  const found: Mesh[] = [];
  root.traverse((node) => (node as Mesh).isMesh && found.push(node as Mesh));
  return found;
}

function bounds(geometry: BufferGeometry, name: string) {
  geometry.computeBoundingBox();
  const { min, max } = geometry.boundingBox!;
  for (const [actual, wanted] of [[min.toArray(), expected(name).min], [max.toArray(), expected(name).max]] as const) {
    actual.forEach((value, axis) => expect(value).toBeCloseTo(wanted[axis], 2));
  }
  expect([...geometry.getAttribute("position").array].every(Number.isFinite)).toBe(true);
}

function color(geometry: BufferGeometry, vertex: number): number[] {
  const linear = geometry.getAttribute("color");
  const value = new Color(linear.getX(vertex), linear.getY(vertex), linear.getZ(vertex)).getRGB({ r: 0, g: 0, b: 0 }, SRGBColorSpace);
  return [value.r, value.g, value.b].map((channel) => Math.round(channel * 255));
}

describe("mesh export files", () => {
  test("OBJ zip loads with its material and texture", () => {
    const files = unzip(golden("obj-zip"));
    expect(Object.keys(files)).toEqual(expected("obj-zip").entries);
    expect(Buffer.from(files["texture.png"]!).toString("base64")).toBe(fixture.mesh.texture.base64);
    const material = new MTLLoader().parse(strFromU8(files["model.mtl"]!), "").materialsInfo["material"]!;
    expect(material.map_kd).toBe("texture.png");
    const [mesh] = meshes(new OBJLoader().parse(strFromU8(files["model.obj"]!)));
    const geometry = mesh!.geometry;
    expect(geometry.getAttribute("position").count).toBe(expected("obj-zip").triangles * 3);
    bounds(geometry, "obj-zip");
    expect(color(geometry, 0)).toEqual(fixture.mesh.colors[fixture.mesh.indices[0][0]]);
    const corners: number[] = fixture.mesh.indices.flat();
    corners.forEach((vertex, corner) => {
      expect([geometry.getAttribute("uv").getX(corner), geometry.getAttribute("uv").getY(corner)]).toEqual(fixture.mesh.uvs[vertex]);
    });
  });

  test("binary STL carries unit facet normals that match the winding", () => {
    const geometry = new STLLoader().parse(buffer(golden("stl")));
    expect(geometry.getAttribute("position").count).toBe(expected("stl").triangles * 3);
    bounds(geometry, "stl");
    const stored = [...geometry.getAttribute("normal").array];
    geometry.computeVertexNormals();
    [...geometry.getAttribute("normal").array].forEach((value, index) => expect(value).toBeCloseTo(stored[index]!, 4));
  });

  test("binary PLY mesh keeps colours, texture coordinates and faces", () => {
    const geometry = new PLYLoader().parse(buffer(golden("ply-mesh")));
    expect(geometry.index!.count).toBe(expected("ply-mesh").triangles * 3);
    expect([...geometry.index!.array]).toEqual(fixture.mesh.indices.flat());
    bounds(geometry, "ply-mesh");
    fixture.mesh.colors.forEach((wanted: number[], vertex: number) => expect(color(geometry, vertex)).toEqual(wanted));
    expect([...geometry.getAttribute("uv").array]).toEqual(fixture.mesh.uvs.flat());
  });

  test("binary PLY cloud is points only", () => {
    const geometry = new PLYLoader().parse(buffer(golden("ply-cloud")));
    expect(geometry.index).toBeNull();
    expect(geometry.getAttribute("position").count).toBe(fixture.mesh.positions.length);
    expect(geometry.getAttribute("uv")).toBeUndefined();
    bounds(geometry, "ply-cloud");
  });

  test("3MF is a package three.js reads with units and colours", () => {
    const files = unzip(golden("3mf"));
    expect(Object.keys(files)).toEqual(expected("3mf").entries);
    for (const file of Object.values(files)) {
      const document = new XmlParser().parseFromString(strFromU8(file), "application/xml");
      expect(document.getElementsByTagName("parsererror").length).toBe(0);
    }
    const model = new XmlParser().parseFromString(strFromU8(files["3D/3dmodel.model"]!), "application/xml");
    expect(model.documentElement.getAttribute("unit")).toBe("millimeter");
    expect(model.documentElement.namespaceURI).toBe("http://schemas.microsoft.com/3dmanufacturing/core/2015/02");
    expect(model.getElementsByTagNameNS("http://schemas.microsoft.com/3dmanufacturing/material/2015/02", "color").length).toBe(fixture.mesh.colors.length);
    const [mesh] = meshes(new ThreeMFLoader().parse(buffer(golden("3mf"))));
    const geometry = mesh!.geometry;
    expect(geometry.getAttribute("position").count).toBe(expected("3mf").triangles * 3);
    bounds(geometry, "3mf");
    expect(color(geometry, 0)).toEqual(fixture.mesh.colors[fixture.mesh.indices[0][0]]);
  });

  test("textured GLB loads with its image, flipped texture coordinates and faces", async () => {
    const [mesh] = meshes((await new GLTFLoader().parseAsync(buffer(golden("glb")), "")).scene);
    const geometry = mesh!.geometry;
    expect([...geometry.index!.array]).toEqual(fixture.mesh.indices.flat());
    bounds(geometry, "glb");
    expect([...geometry.getAttribute("uv").array]).toEqual(fixture.mesh.uvs.flatMap(([u, v]: number[]) => [u, 1 - v!]));
    expect(geometry.getAttribute("color")).toBeUndefined();
    const image = (mesh!.material as MeshStandardMaterial).map!.image as { bytes: Uint8Array };
    expect(Buffer.from(image.bytes).toString("base64")).toBe(fixture.mesh.texture.base64);
  });

  test("untextured GLB keeps its vertex colours", async () => {
    const [mesh] = meshes((await new GLTFLoader().parseAsync(buffer(golden("glb-colours")), "")).scene);
    expect((mesh!.material as MeshStandardMaterial).map).toBeNull();
    fixture.mesh.colors.forEach((wanted: number[], vertex: number) => expect(color(mesh!.geometry, vertex)).toEqual(wanted));
  });

  test("LAS cloud is read back by the independent Python parser", () => {
    const script = fileURLToPath(new URL("./🐍️.py", import.meta.url));
    const run = Bun.spawnSync([process.platform === "win32" ? "python" : "python3", script], { stdin: golden("las") });
    expect(run.exitCode).toBe(0);
    const cloud = JSON.parse(run.stdout.toString());
    expect([cloud.version, cloud.format, cloud.points.length]).toEqual(["1.2", 2, fixture.mesh.positions.length]);
    expect([cloud.min, cloud.max]).toEqual([expected("las").min, expected("las").max]);
    cloud.points.forEach((point: { position: number[]; color: number[] }, index: number) => {
      point.position.forEach((value, axis) => expect(value).toBeCloseTo(fixture.mesh.positions[index][axis] * 2 + [1, 2, 3][axis]!, 3));
      expect(point.color).toEqual(fixture.mesh.colors[index]);
    });
  });
});
