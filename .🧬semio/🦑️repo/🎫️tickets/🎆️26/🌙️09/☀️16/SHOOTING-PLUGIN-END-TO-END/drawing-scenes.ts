/** 🎬️ The benchmark and identity scenes of the drawing exporter: spheres, box fields, pins, crossing solids, glass and layered lines. */
import * as THREE from "three";
import { ICON_SOURCE_LAYER } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";

export type SceneKind = "sphere" | "boxes" | "pins" | "field" | "crossing" | "glass" | "slabs";

const material = (color: THREE.ColorRepresentation, more: THREE.MeshStandardMaterialParameters = {}) => new THREE.MeshStandardMaterial({ color, ...more });

function sphere(triangles: number): THREE.Group {
  const segments = Math.round(Math.sqrt(triangles));
  return new THREE.Group().add(new THREE.Mesh(new THREE.SphereGeometry(10, segments, Math.round(segments / 2) + 1), material("#8899aa")));
}

function boxes(triangles: number): THREE.Group {
  const group = new THREE.Group();
  const geometry = new THREE.BoxGeometry(0.8, 0.8, 0.8), paint = material("#aa8855");
  const count = Math.round(triangles / 12), side = Math.ceil(Math.cbrt(count));
  for (let index = 0; index < count; index++) {
    const mesh = new THREE.Mesh(geometry, paint);
    mesh.position.set((index % side) - side / 2, (Math.floor(index / side) % side) - side / 2, Math.floor(index / side / side) - side / 2);
    group.add(mesh);
  }
  return group;
}

/** 📌️ The box field of the Rust benchmark: `relief` 1.5 is its city, 15 its pins. */
function field(triangles: number, relief: number): THREE.Group {
  const group = new THREE.Group();
  const paint = material("#8090a0"), side = Math.round(Math.sqrt(triangles / 12)), step = 6 / side;
  for (let index = 0; index < side * side; index++) {
    const height = step * relief * (0.2 + (0.8 * ((index * 7) % 11)) / 11);
    const mesh = new THREE.Mesh(new THREE.BoxGeometry(step * 0.7, step * 0.7, height), paint);
    mesh.position.set((index % side) * step - 3 + step * 0.35, Math.floor(index / side) * step - 3 + step * 0.35, height / 2);
    group.add(mesh);
  }
  return group;
}

function random(seed: number): () => number {
  return () => (seed = (seed * 48271) % 2147483647) / 2147483647;
}

/** 🪨️ Solids of three layers and several colours that pass through each other, with authored lines. */
function crossing(triangles: number, glass: boolean): THREE.Group {
  const group = new THREE.Group(), next = random(77);
  const colors = ["#8090a0", "#c04030", "#30a060", "#e0c040"];
  const count = Math.max(6, Math.round(triangles / 60));
  for (let index = 0; index < count; index++) {
    const size = 0.5 + next() * 1.5;
    const shape = [new THREE.BoxGeometry(size, size * 1.4, size), new THREE.IcosahedronGeometry(size, 1), new THREE.CylinderGeometry(size * 0.4, size * 0.7, size * 2, 12), new THREE.TorusGeometry(size, size * 0.3, 5, 9)][index % 4]!;
    const mesh = new THREE.Mesh(shape, material(colors[Math.floor(next() * 4)]!, glass && index % 3 === 0 ? { transparent: true, opacity: 0.4, side: THREE.DoubleSide } : index % 5 === 0 ? { side: THREE.DoubleSide } : {}));
    mesh.position.set(next() * 6 - 3, next() * 6 - 3, next() * 6 - 3);
    mesh.rotation.set(next() * 6, next() * 6, next() * 6);
    mesh.userData[ICON_SOURCE_LAYER] = ["Structure", "Skin", ""][index % 3];
    group.add(mesh);
  }
  const strip = new THREE.BufferGeometry().setFromPoints(Array.from({ length: 40 }, (_, at) => new THREE.Vector3(Math.cos(at / 5) * 4, Math.sin(at / 5) * 4, at / 8 - 2.5)));
  const line = new THREE.Line(strip, new THREE.LineBasicMaterial({ color: "#000000" }));
  line.userData[ICON_SOURCE_LAYER] = "Lines";
  return group.add(line);
}

/** 🧱️ Walls and slabs that touch, overlap and coincide, on the grid buildings are drawn on. */
function slabs(): THREE.Group {
  const group = new THREE.Group();
  const wall = (layer: string, color: string, low: number[], high: number[]) => {
    const mesh = new THREE.Mesh(new THREE.BoxGeometry(high[0]! - low[0]!, high[1]! - low[1]!, high[2]! - low[2]!), material(color));
    mesh.position.set((low[0]! + high[0]!) / 2, (low[1]! + high[1]!) / 2, (low[2]! + high[2]!) / 2);
    mesh.userData[ICON_SOURCE_LAYER] = layer;
    group.add(mesh);
  };
  wall("Walls", "#b0a090", [0, 0, 0], [6, 0.3, 3]);
  wall("Walls", "#b0a090", [0, 0.3, 0], [0.3, 4, 3]);
  wall("Walls", "#b0a090", [5.7, 0, 0], [6, 4, 3]);
  wall("Walls", "#b0a090", [0, 3.7, 0], [6, 4, 3]);
  wall("Walls", "#907060", [3, 0.3, 0], [3.2, 3.7, 3]);
  wall("Columns", "#707070", [2.9, 1.8, 0], [3.3, 2.2, 3]);
  wall("Slabs", "#a0a0a0", [-0.5, -0.5, -0.3], [6.5, 4.5, 0]);
  wall("Slabs", "#a0a0a0", [-0.5, -0.5, 3], [6.5, 4.5, 3.3]);
  return group;
}

export function buildScene(kind: SceneKind, triangles: number): THREE.Group {
  switch (kind) {
    case "sphere": return sphere(triangles);
    case "boxes": return boxes(triangles);
    case "pins": return field(triangles, 15);
    case "field": return field(triangles, 1.5);
    case "crossing": return crossing(triangles, false);
    case "glass": return crossing(triangles, true);
    case "slabs": return slabs();
  }
}
