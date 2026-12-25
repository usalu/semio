import { describe, expect, test } from "bun:test";
import * as THREE from "three";
import { gumballRaycastOwnedAtClientPoint } from "./🟦️.ts";
import { GUMBALL_RING_PICK_TUBE, GUMBALL_RING_RADIUS, GUMBALL_RING_TUBE } from "../🔩️gumball-handles/🟦️.tsx";

const side = 1000;
const half = 2;
const canvas = { getBoundingClientRect: () => ({ left: 0, top: 0, width: side, height: side }) } as HTMLElement;
const camera = new THREE.OrthographicCamera(-half, half, half, -half, 0.1, 100);
camera.position.set(0, 0, 10);
camera.updateMatrixWorld(true);
const pixel = (x: number, y: number) => [((x / half + 1) / 2) * side, ((1 - y / half) / 2) * side] as const;

function handle(kind: string, geometry: THREE.BufferGeometry, userData: Record<string, unknown> = {}, z = 0): THREE.Group {
  const group = new THREE.Group();
  group.userData = { gumballHandleKind: kind };
  const mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial());
  mesh.userData = userData;
  mesh.position.z = z;
  group.add(mesh);
  return group;
}

describe("gumball rotate ring grab band", () => {
  const root = new THREE.Group();
  root.add(handle("rotateZ", new THREE.TorusGeometry(GUMBALL_RING_RADIUS, GUMBALL_RING_PICK_TUBE, 8, 96), { gumballHandleBand: true }, 0.5));
  root.updateMatrixWorld(true);
  const at = (x: number, y: number) => gumballRaycastOwnedAtClientPoint(camera, canvas, ...pixel(x, y), root)?.kind ?? null;

  test("a press a few pixels beside the thin ring grabs it, one well beside it does not", () => {
    expect(GUMBALL_RING_PICK_TUBE).toBeGreaterThan(GUMBALL_RING_TUBE * 4);
    for (const off of [-0.8, 0, 0.8]) expect(at(GUMBALL_RING_RADIUS + off * GUMBALL_RING_PICK_TUBE, 0)).toBe("rotateZ");
    for (const off of [-1.5, 1.5]) expect(at(GUMBALL_RING_RADIUS + off * GUMBALL_RING_PICK_TUBE, 0)).toBeNull();
  });

  test("a handle drawn under the pointer wins over a nearer grab band", () => {
    root.add(handle("moveX", new THREE.BoxGeometry(0.1, 0.1, 0.1)).translateX(GUMBALL_RING_RADIUS));
    root.updateMatrixWorld(true);
    expect(at(GUMBALL_RING_RADIUS, 0)).toBe("moveX");
  });
});
