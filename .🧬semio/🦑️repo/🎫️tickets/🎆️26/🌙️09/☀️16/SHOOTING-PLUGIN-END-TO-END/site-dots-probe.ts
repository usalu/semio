/** 🔬️ Lists the short isolated chains of a wavy height field drawing: `bun site-dots-probe.ts [side] [size]`. */
import * as THREE from "three";
import { drawIconSvg } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";

const [side = 750, size = 750] = import.meta.main ? process.argv.slice(2).map(Number) : [];
const geometry = new THREE.BufferGeometry();
const positions = new Float32Array((side + 1) ** 2 * 3), indices = new Uint32Array(side ** 2 * 6);
for (let row = 0, at = 0; row <= side; row++) for (let column = 0; column <= side; column++, at += 3) {
  const x = column / side * 20, z = row / side * 20;
  positions.set([x, Math.sin(x) * Math.cos(z), z], at);
}
for (let row = 0, at = 0; row < side; row++) for (let column = 0; column < side; column++, at += 6) {
  const a = row * (side + 1) + column, b = a + side + 1;
  indices.set([a, b, a + 1, a + 1, b, b + 1], at);
}
geometry.setAttribute("position", new THREE.BufferAttribute(positions, 3)).setIndex(new THREE.BufferAttribute(indices, 1));
geometry.computeVertexNormals();
const scene = new THREE.Scene().add(new THREE.Mesh(geometry, new THREE.MeshStandardMaterial({ color: "#8899aa", side: THREE.DoubleSide })));
scene.updateMatrixWorld(true);
const center = new THREE.Vector3(10, 0, 10), radius = 14.2;

export interface Short { readonly section: string; readonly closed: boolean; readonly extent: number; readonly touches: boolean; readonly points: number[][] }

/** 📷️ One drawing from a direction and its chains no longer than six pixels. */
export async function draw(elevation: number, azimuth: number): Promise<{ short: Short[]; milliseconds: number }> {
  const camera = new THREE.PerspectiveCamera(30, 1, 0.5, 500);
  camera.position.set(Math.sin(azimuth) * Math.cos(elevation), Math.sin(elevation), Math.cos(azimuth) * Math.cos(elevation)).multiplyScalar(radius * 4).add(center);
  camera.lookAt(center);
  const started = performance.now();
  const svg = await drawIconSvg(scene, camera, { assetUrl: "x.glb", format: "svg", width: size, height: size, background: "#ffffff", camera: { position: [1, 1, 1], target: [0, 0, 0], up: [0, 1, 0], zoom: 1, projection: "perspective" }, drawing: { outlineLines: true } } as never, { stroke: "#000000" });
  const milliseconds = Math.round(performance.now() - started);
  const chains = [...svg.matchAll(/<g id="(\w+)-lines"[^>]*>(.*?)<\/g>/g)].flatMap(([, section, body]) => [...body!.matchAll(/M[^M"]+/g)].map(([data]) => ({ section: section!, closed: data.endsWith("Z"), points: [...data.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map(([, x, y]) => [Number(x), Number(y)]) })));
  const short = chains.flatMap((chain) => {
    const xs = chain.points.map((p) => p[0]!), ys = chain.points.map((p) => p[1]!);
    const extent = Math.hypot(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys));
    if (extent > 6) return [];
    const touches = chains.some((other) => other !== chain && other.points.some((q) => chain.points.some((p) => Math.hypot(p[0]! - q[0]!, p[1]! - q[1]!) < 1.5)));
    return [{ ...chain, extent, touches }];
  });
  return { short, milliseconds };
}

if (import.meta.main) {
  for (const elevation of [0.45, 0.55, 0.65, 0.75]) for (const azimuth of [0.1, 0.3, 0.5, 0.8]) {
    const { short, milliseconds } = await draw(elevation, azimuth);
    const isolated = short.filter((chain) => !chain.touches);
    console.log(`elevation ${elevation} azimuth ${azimuth}: ${short.length} short, ${isolated.length} isolated, ${milliseconds} ms`);
    for (const { section, extent, points } of isolated.slice(0, 6)) console.log(`  ${section} n=${points.length} extent=${extent.toFixed(2)} at ${points[0]}`);
  }
}
