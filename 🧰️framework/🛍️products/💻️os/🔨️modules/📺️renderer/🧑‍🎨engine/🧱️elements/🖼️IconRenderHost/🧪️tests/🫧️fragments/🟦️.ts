/** 🫧️ No isolated dots in a smooth surface, small solids stay; the ink of the drawings is measured on a raster of librsvg. */
import { readFileSync } from "node:fs";
import sharp from "sharp";
import { expect, test } from "bun:test";
import { BoxGeometry, BufferAttribute, BufferGeometry, DoubleSide, Mesh, MeshStandardMaterial, OrthographicCamera, PerspectiveCamera, Scene, SphereGeometry, Vector3, type Camera } from "three";
import { drawIconSvg } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";
import fixture from "../🧫️fixtures/🫧️fragments/🔣️.json";

/** 🔬️ Raster pixels per drawing pixel. */
const ZOOM = 8;

const draw = (geometry: BufferGeometry, camera: Camera, size: number, resolution = 96) => {
  const scene = new Scene().add(new Mesh(geometry, new MeshStandardMaterial({ color: "#8899aa", side: DoubleSide })));
  scene.updateMatrixWorld(true);
  return drawIconSvg(scene, camera, { assetUrl: "x.glb", format: "svg", width: size, height: size, resolution, camera: { position: [0, 0, 1], target: [0, 0, 0], up: [0, 1, 0], zoom: 1, projection: "orthographic" }, drawing: { fill: false, background: false, outlineLines: true } }, { stroke: "#000000" });
};

/** 🏝️ Width and height in drawing pixels of every connected patch of ink. */
async function patches(markup: string, size: number): Promise<[number, number][]> {
  const pixels = size * ZOOM;
  const raster = await sharp(Buffer.from(markup.replace(/width="[^"]*mm" height="[^"]*mm"/, `width="${pixels}" height="${pixels}"`))).raw().ensureAlpha().toBuffer();
  const seen = new Uint8Array(pixels * pixels), found: [number, number][] = [], stack: number[] = [];
  const ink = (at: number) => !seen[at] && raster[4 * at + 3]! > 64;
  for (let start = 0; start < seen.length; start++) {
    if (!ink(start)) continue;
    let left = pixels, right = 0, top = pixels, bottom = 0;
    seen[start] = 1;
    stack.push(start);
    while (stack.length) {
      const at = stack.pop()!, x = at % pixels, y = (at - x) / pixels;
      left = Math.min(left, x); right = Math.max(right, x); top = Math.min(top, y); bottom = Math.max(bottom, y);
      for (const next of [x > 0 ? at - 1 : at, x + 1 < pixels ? at + 1 : at, y > 0 ? at - pixels : at, y + 1 < pixels ? at + pixels : at]) {
        if (!ink(next)) continue;
        seen[next] = 1;
        stack.push(next);
      }
    }
    found.push([(right - left + 1) / ZOOM, (bottom - top + 1) / ZOOM]);
  }
  return found;
}

function wavy(side: number): BufferGeometry {
  const positions = new Float32Array((side + 1) ** 2 * 3), indices = new Uint32Array(side ** 2 * 6);
  for (let row = 0, at = 0; row <= side; row++) for (let column = 0; column <= side; column++, at += 3) {
    const x = (column / side) * 20, z = (row / side) * 20;
    positions.set([x, Math.sin(x) * Math.cos(z), z], at);
  }
  for (let row = 0, at = 0; row < side; row++) for (let column = 0; column < side; column++, at += 6) {
    const a = row * (side + 1) + column, b = a + side + 1;
    indices.set([a, b, a + 1, a + 1, b, b + 1], at);
  }
  return new BufferGeometry().setAttribute("position", new BufferAttribute(positions, 3)).setIndex(new BufferAttribute(indices, 1));
}

test("a smooth wavy surface has no isolated dots", async () => {
  const { side, size, views } = fixture.wavy;
  const geometry = wavy(side), middle = new Vector3(10, 0, 10);
  for (const { elevation, azimuth } of views) {
    const camera = new PerspectiveCamera(30, 1, 0.5, 500);
    camera.position.set(Math.sin(azimuth) * Math.cos(elevation), Math.sin(elevation), Math.cos(azimuth) * Math.cos(elevation)).multiplyScalar(14.2 * 4).add(middle);
    camera.lookAt(middle);
    const found = await patches(await draw(geometry, camera, size), size);
    expect(found.length).toBeGreaterThan(0);
    expect({ elevation, azimuth, dots: found.filter(([width, height]) => Math.hypot(width, height) < 2.5) }).toEqual({ elevation, azimuth, dots: [] });
  }
}, 60_000);

test("small solids keep their lines at every resolution", async () => {
  const { size, resolutions, cases } = fixture.solids;
  for (const { name, solid, extent } of cases) {
    const geometry = solid === "box" ? new BoxGeometry(extent, extent, extent) : new SphereGeometry(extent / 2, 24, 16);
    for (const resolution of resolutions) {
      const scale = resolution / 96, pixels = size * scale;
      const camera = new OrthographicCamera(-size / 2, size / 2, size / 2, -size / 2, 0.1, 100);
      camera.position.set(0, 0, 20);
      const found = await patches(await draw(geometry, camera, pixels, resolution), pixels);
      expect({ name, resolution, patches: found.length }).toEqual({ name, resolution, patches: 1 });
      for (const span of found[0]!) expect(span).toBeGreaterThanOrEqual(extent * scale);
    }
  }
});
