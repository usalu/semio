import { expect, test } from "bun:test";
import { BoxGeometry, Mesh, Vector3 } from "three";
import { OBJExporter } from "three/examples/jsm/exporters/OBJExporter.js";
import { STLExporter } from "three/examples/jsm/exporters/STLExporter.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import fixture from "./🔣️stepped-exchange.json";

const { width, depth, height } = fixture.box;
const box = new Mesh(new BoxGeometry(width, depth, height));

const volume = (positions: ArrayLike<number>) => {
  let sum = 0;
  for (let index = 0; index < positions.length; index += 9) {
    const [a, b, c] = [0, 3, 6].map((corner) => new Vector3(positions[index + corner], positions[index + corner + 1], positions[index + corner + 2]));
    sum += a!.dot(b!.cross(c!)) / 6;
  }
  return Math.abs(sum);
};

test("Three writes and reads the binary STL sizes the stepped export answers", () => {
  const bytes = new STLExporter().parse(box, { binary: true }) as DataView;
  expect(bytes.byteLength).toBe(fixture.oracle.stlBytes);
  expect(Buffer.from(bytes.buffer).toString("base64").length).toBe(fixture.oracle.stlBase64Characters);
  const read = new STLLoader().parse(bytes.buffer as ArrayBuffer).getAttribute("position");
  expect(read.count / 3).toBe(fixture.oracle.triangles);
  expect(volume(read.array)).toBeCloseTo(fixture.oracle.volume, 6);
});

test("Three reads the same box from OBJ", () => {
  const read = new OBJLoader().parse(new OBJExporter().parse(box)).children[0] as Mesh;
  const positions = read.geometry.getAttribute("position");
  expect(positions.count / 3).toBe(fixture.oracle.triangles);
  expect(volume(positions.array)).toBeCloseTo(fixture.oracle.volume, 6);
});
