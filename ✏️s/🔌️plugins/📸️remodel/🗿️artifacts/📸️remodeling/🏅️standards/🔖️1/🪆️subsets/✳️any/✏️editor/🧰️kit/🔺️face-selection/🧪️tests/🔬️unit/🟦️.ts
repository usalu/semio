/** 🔮️ Third-party oracle of the face-selection fixture: three.js welds the corners for growing and connected parts, and its
 * camera projection and ray caster judge which faces of the two walls a gesture covers. */
import { expect, test } from "bun:test";
import { BufferAttribute, BufferGeometry, Mesh, MeshBasicMaterial, PerspectiveCamera, PlaneGeometry, Raycaster, DoubleSide, Triangle, Vector3 } from "three";
import { mergeVertices } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import fixture from "../🧫️fixtures/🔣️.json";

const geometry = new BufferGeometry();
geometry.setAttribute("position", new BufferAttribute(new Float32Array(fixture.positions.flat()), 3));
geometry.setIndex(fixture.triangles.flat());
const index = Array.from(mergeVertices(geometry, 1e-6).getIndex()!.array);
const faces = Array.from({ length: index.length / 3 }, (_, at) => index.slice(at * 3, at * 3 + 3));

const grown = (selected: number[]) => {
  const corners = new Set(selected.flatMap((face) => faces[face]!));
  return faces.flatMap((face, at) => (!selected.includes(at) && face.some((corner) => corners.has(corner)) ? [at] : []));
};

const connected = (selected: number[]) => {
  let all = selected;
  for (let added = grown(all); added.length > 0; added = grown(all)) all = [...all, ...added];
  return all.filter((face) => !selected.includes(face)).sort((a, b) => a - b);
};

test("three.js agrees with the grown and connected faces", () => {
  for (const entry of fixture.cases) {
    expect(grown(entry.selected)).toEqual(entry.grown);
    expect(connected(entry.selected)).toEqual(entry.connected);
  }
});

const { side, frontColumns, backDepth, eye, target, up, gestures } = fixture.scene;

const centres: Vector3[] = [];
for (const [columns, depth] of [[side, backDepth], [frontColumns, 0]] as const) {
  for (let row = 0; row < side; row += 1) {
    for (let column = 0; column < columns; column += 1) {
      centres.push(new Vector3(column + 1 / 3, row + 1 / 3, depth), new Vector3(column + 2 / 3, row + 2 / 3, depth));
    }
  }
}

const inside = (polygon: Vector3[], at: Vector3) =>
  polygon.reduce((within, corner, index) => {
    const previous = polygon[(index + polygon.length - 1) % polygon.length]!;
    return (corner.y > at.y) !== (previous.y > at.y) && at.x < ((previous.x - corner.x) * (at.y - corner.y)) / (previous.y - corner.y) + corner.x ? !within : within;
  }, false);

test("three.js agrees with the faces the gestures cover", () => {
  const camera = new PerspectiveCamera(50, 1, 1, 1000);
  camera.position.set(eye[0]!, eye[1]!, eye[2]!);
  camera.up.set(up[0]!, up[1]!, up[2]!);
  camera.lookAt(target[0]!, target[1]!, target[2]!);
  camera.updateMatrixWorld();
  const front = new Mesh(new PlaneGeometry(frontColumns, side), new MeshBasicMaterial({ side: DoubleSide }));
  front.position.set(frontColumns / 2, side / 2, 0);
  front.updateMatrixWorld();
  const caster = new Raycaster();
  const direction = new Vector3();
  const seen = (centre: Vector3) => {
    const distance = direction.copy(centre).sub(camera.position).length();
    caster.set(camera.position, direction.divideScalar(distance));
    const hit = caster.intersectObject(front)[0];
    return !hit || hit.distance >= distance - 1e-6;
  };
  for (const gesture of gestures) {
    const drawn = gesture.points.map((point) => new Vector3(point[0], point[1], point[2]).project(camera));
    const [a, b] = [drawn[0]!, drawn[drawn.length - 1]!];
    const polygon = gesture.lasso ? drawn : [a, new Vector3(b.x, a.y, 0), b, new Vector3(a.x, b.y, 0)];
    let count = 0;
    let sum = 0;
    centres.forEach((centre, face) => {
      if (inside(polygon, centre.clone().project(camera)) && (gesture.through || seen(centre))) {
        count += 1;
        sum += face;
      }
    });
    expect([gesture.name, count, sum]).toEqual([gesture.name, (gesture as { faces?: number }).faces ?? count, (gesture as { sum?: number }).sum ?? sum]);
    console.log(gesture.name, count, sum);
  }
});

test("three.js triangles agree with the click patches", () => {
  const meshes = [
    { positions: fixture.positions, triangles: fixture.triangles, cases: fixture.patches },
    { positions: fixture.fold.positions, triangles: fixture.fold.triangles, cases: [fixture.fold] },
  ];
  for (const { positions, triangles, cases } of meshes) {
    const soup = triangles.map((corners) => new Triangle(...(corners.map((at) => new Vector3(...(positions[at] as [number, number, number]))) as [Vector3, Vector3, Vector3])));
    const touching = (a: Triangle, b: Triangle) => [a.a, a.b, a.c].some((corner) => [b.a, b.b, b.c].some((other) => corner.equals(other)));
    for (const { face, radius, faces } of cases) {
      const seed = soup[face];
      const fits = (other: Triangle) => other.getNormal(new Vector3()).dot(seed!.getNormal(new Vector3())) >= 0.5 && other.getMidpoint(new Vector3()).distanceTo(seed!.getMidpoint(new Vector3())) <= radius;
      const found = seed ? [face] : [];
      for (let at = 0; at < found.length; at += 1) soup.forEach((other, index) => !found.includes(index) && touching(soup[found[at]!]!, other) && fits(other) && found.push(index));
      expect(found.sort((a, b) => a - b)).toEqual(faces);
    }
  }
});
