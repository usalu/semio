/** 🧪️ Judges an exported file by reading it with a third-party parser; answers what it holds or throws. */
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";

const require = createRequire(new URL("../../../../../../../package.json", import.meta.url));
const need = (condition, message) => {
  if (!condition) throw new Error(message);
};
const buffer = (bytes) => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);

const vertices = (object) => {
  let count = 0;
  if (object.isBufferGeometry) return object.getAttribute("position")?.count ?? 0;
  object.traverse((child) => (count += child.geometry?.getAttribute("position")?.count ?? 0));
  return count;
};

const PARSERS = {
  svg: (bytes) => {
    const text = bytes.toString("utf8");
    const { XMLValidator, XMLParser } = require("fast-xml-parser");
    need(XMLValidator.validate(text) === true, "not well-formed XML");
    need(new XMLParser({ ignoreAttributes: false }).parse(text).svg !== undefined, "no <svg> root");
    const shapes = text.match(/<(path|rect|circle|ellipse|line|polyline|polygon|text|image)\b/g)?.length ?? 0;
    need(shapes > 0, "no shape in the SVG");
    return `${shapes} shapes`;
  },
  pdf: async (bytes) => {
    const { getDocument } = await import(require.resolve("pdfjs-dist/legacy/build/pdf.mjs"));
    const document = await getDocument({ data: new Uint8Array(bytes), verbosity: 0 }).promise;
    const operators = await (await document.getPage(1)).getOperatorList();
    need(operators.fnArray.length > 0, "the page draws nothing");
    return `${document.numPages} page, ${operators.fnArray.length} operators`;
  },
  png: (bytes) => {
    const { PNG } = require("pngjs");
    const image = PNG.sync.read(bytes);
    const colours = new Set();
    for (let i = 0; i < image.data.length && colours.size < 2; i += 4) colours.add(image.data.readUInt32BE(i));
    need(colours.size > 1, "a single colour");
    return `${image.width}x${image.height}`;
  },
  dxf: (bytes) => {
    const lines = bytes.toString("utf8").split(/\r?\n/).map((line) => line.trim());
    need(lines.includes("SECTION") && lines.includes("ENTITIES") && lines.includes("EOF"), "no SECTION/ENTITIES/EOF");
    const entities = lines.filter((line) => /^(LINE|LWPOLYLINE|POLYLINE|3DFACE|CIRCLE|ARC|TEXT|MTEXT|SPLINE|HATCH|SOLID)$/.test(line)).length;
    need(entities > 0, "no entity");
    return `${entities} entities`;
  },
  dwg: (bytes) => {
    need(/^AC10\d\d/.test(bytes.subarray(0, 6).toString("latin1")), "no AC10xx header");
    return `${bytes.length} bytes (header only)`;
  },
  json: (bytes) => `${Object.keys(JSON.parse(bytes.toString("utf8"))).length} keys`,
  txt: (bytes) => {
    need(bytes.toString("utf8").trim().length > 0, "empty");
    return `${bytes.length} bytes`;
  },
  stl: async (bytes) => {
    const { STLLoader } = await import(require.resolve("three/examples/jsm/loaders/STLLoader.js"));
    const count = vertices(new STLLoader().parse(buffer(bytes)));
    need(count > 0, "no triangle");
    return `${count / 3} triangles`;
  },
  obj: async (bytes) => {
    const { OBJLoader } = await import(require.resolve("three/examples/jsm/loaders/OBJLoader.js"));
    const count = vertices(new OBJLoader().parse(bytes.toString("utf8")));
    need(count > 0, "no vertex");
    return `${count} vertices`;
  },
  ply: async (bytes) => {
    const { PLYLoader } = await import(require.resolve("three/examples/jsm/loaders/PLYLoader.js"));
    const count = vertices(new PLYLoader().parse(buffer(bytes)));
    need(count > 0, "no vertex");
    return `${count} vertices`;
  },
  gltf: (bytes) => {
    const document = JSON.parse(bytes.toString("utf8"));
    need(document.asset?.version === "2.0" && document.meshes?.length, "no glTF 2.0 mesh");
    return `${document.meshes.length} meshes`;
  },
  glb: (bytes) => {
    need(bytes.subarray(0, 4).toString("latin1") === "glTF" && bytes.readUInt32LE(8) === bytes.length, "no GLB header of this length");
    return PARSERS.gltf(bytes.subarray(20, 20 + bytes.readUInt32LE(12)));
  },
  las: (bytes) => {
    need(bytes.subarray(0, 4).toString("latin1") === "LASF", "no LASF header");
    const points = bytes.readUInt32LE(107);
    need(points > 0, "no point");
    return `${points} points`;
  },
  step: (bytes) => {
    const text = bytes.toString("utf8").trim();
    need(text.startsWith("ISO-10303-21;") && text.endsWith("END-ISO-10303-21;"), "no ISO-10303-21 frame");
    const entities = text.match(/^#\d+\s*=/gm)?.length ?? 0;
    need(entities > 0, "no entity");
    return `${entities} entities`;
  },
  stp: (bytes) => PARSERS.step(bytes),
  "semio-archive": (bytes) => {
    need(bytes.length > 100, "too small for an archive");
    return `${bytes.length} bytes (size only)`;
  },
};

export async function parseExport(name, path) {
  const extension = name.split(".").pop().toLowerCase();
  const parser = PARSERS[extension];
  need(parser, `no parser for .${extension}`);
  const bytes = readFileSync(path);
  return `${name}: ${await parser(bytes)}`;
}
