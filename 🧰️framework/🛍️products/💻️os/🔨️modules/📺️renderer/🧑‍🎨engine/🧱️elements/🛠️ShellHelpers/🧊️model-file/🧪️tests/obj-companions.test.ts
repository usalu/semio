import { ok } from "node:assert/strict";
import { createHash } from "node:crypto";
import { posix } from "node:path";
import { describe, expect, test } from "vitest";
import Ajv2020 from "ajv/dist/2020.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { Mesh } from "three";
import { PNG } from "pngjs";
import { MTLLoader } from "three/examples/jsm/loaders/MTLLoader.js";

import schema from "./🧫️fixtures/obj-companions.schema.json";
import fixture from "./🧫️fixtures/obj-companions.cases.json";
const validate = new Ajv2020({ allErrors: true, strict: true }).compile(schema);

describe("OBJ companion manifest schema", () => {
  for (const row of fixture.cases) test(row.name, () => expect(validate(row.manifest)).toBe(row.valid));
  for (const row of fixture.semanticCases) test(`${row.name} requires graph validation`, () => {
    expect(validate(row.manifest)).toBe(row.schemaValid);
    expect(row.accepted).toBe(false);
    expect(row.reason).toBeTruthy();
  });
});

test("Three independently reads the authored geometry, materials and texture references", () => {
  const { obj, mtl, expected } = fixture.oracle;
  const object = new OBJLoader().parse(obj);
  const library = new MTLLoader().parse(mtl, "");
  ok("materialLibraries" in object && Array.isArray(object.materialLibraries));
  const [libraryPath] = object.materialLibraries;
  ok(typeof libraryPath === "string");
  expect(object.materialLibraries).toEqual(expected.libraries);
  const files = fixture.cases[0].manifest.files;
  const primary = files.find(file => file.role === "obj");
  const mtlFile = files.find(file => file.role === "mtl");
  const texture = files.find(file => file.role === "texture");
  ok(primary && mtlFile && texture);
  const texturePath = library.materialsInfo.painted.map_kd;
  ok(typeof texturePath === "string");
  expect(posix.join(posix.dirname(primary.path), libraryPath)).toBe(mtlFile.path);
  expect(posix.join(posix.dirname(mtlFile.path), texturePath)).toBe(texture.path);
  const picture = PNG.sync.read(Buffer.from(fixture.oracle.textureBase64, "base64"));
  expect([picture.width, picture.height]).toEqual([2, 2]);
  expect(Array.from(picture.data)).toEqual(expected.texturePixels);
  for (const [file, bytes] of [[primary, Buffer.from(obj)], [mtlFile, Buffer.from(mtl)], [texture, Buffer.from(fixture.oracle.textureBase64, "base64")]] as const) {
    expect(bytes.byteLength).toBe(file.byteLength);
    expect(createHash("sha256").update(bytes).digest("hex")).toBe(file.sha256);
  }
  for (const material of expected.materials) {
    const info = library.materialsInfo[material.name];
    expect(info.kd).toEqual(material.rgb);
    expect(Number(info.d)).toBe(material.alpha);
    const declared = fixture.cases[0].manifest.materials.find(entry => entry.name === material.name);
    ok(declared);
    expect(declared.diffuse).toEqual(info.kd);
    expect(declared.alpha).toBe(Number(info.d));
    if (material.texture !== null) {
      expect(info.map_kd).toBe(material.texture);
      ok(declared.diffuseMap);
      expect(declared.diffuseMap.path).toBe(info.map_kd);
    }
  }
  const meshes: Mesh[] = [];
  object.traverse(child => { if (child instanceof Mesh) meshes.push(child); });
  expect(meshes).toHaveLength(1);
  const mesh = meshes[0];
  ok(Array.isArray(mesh.material));
  expect(mesh.material.map(material => material.name)).toEqual(expected.materials.map(material => material.name));
  expect(mesh.geometry.groups.map(group => [group.start, group.count, group.materialIndex])).toEqual(expected.groups);
  expect(Array.from(mesh.geometry.getAttribute("position").array)).toEqual(expected.positions);
  expect(Array.from(mesh.geometry.getAttribute("uv").array)).toEqual(expected.uv);
});
