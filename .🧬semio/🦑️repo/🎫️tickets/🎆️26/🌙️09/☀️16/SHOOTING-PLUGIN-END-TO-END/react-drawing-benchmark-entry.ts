/** ⏱️ Browser side of the React drawing exporter benchmark: smooth spheres and a field of boxes, cold and after a camera change. */
import * as THREE from "three";
import { drawIconSvg } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";

function sphere(triangles: number): THREE.Group {
  const segments = Math.round(Math.sqrt(triangles));
  const group = new THREE.Group();
  group.add(new THREE.Mesh(new THREE.SphereGeometry(10, segments, Math.round(segments / 2) + 1), new THREE.MeshStandardMaterial({ color: "#8899aa" })));
  return group;
}

function boxes(triangles: number): THREE.Group {
  const group = new THREE.Group();
  const geometry = new THREE.BoxGeometry(0.8, 0.8, 0.8);
  const material = new THREE.MeshStandardMaterial({ color: "#aa8855" });
  const count = Math.round(triangles / 12), side = Math.ceil(Math.cbrt(count));
  for (let index = 0; index < count; index++) {
    const mesh = new THREE.Mesh(geometry, material);
    mesh.position.set((index % side) - side / 2, (Math.floor(index / side) % side) - side / 2, Math.floor(index / side / side) - side / 2);
    group.add(mesh);
  }
  return group;
}

export async function measure(kind: "sphere" | "boxes", triangles: number) {
  const model = kind === "sphere" ? sphere(triangles) : boxes(triangles);
  const scene = new THREE.Scene();
  scene.add(model);
  const radius = new THREE.Box3().setFromObject(model).getBoundingSphere(new THREE.Sphere()).radius;
  const camera = new THREE.OrthographicCamera(-radius, radius, radius, -radius, 0.1, radius * 10);
  const request = { assetUrl: "benchmark.glb", format: "svg" as const, width: 512, height: 512, camera: { position: [1, 1, 1] as const, target: [0, 0, 0] as const, up: [0, 0, 1] as const, zoom: 1, projection: "orthographic" as const }, lights: { ambientIntensity: 0.5, ambientColor: "#ffffff", sunAzimuth: 30, sunElevation: 45, sunIntensity: 1, sunColor: "#ffffff" } };
  const run = async (x: number, y: number, z: number) => {
    camera.position.set(x, y, z).normalize().multiplyScalar(radius * 3);
    camera.up.set(0, 0, 1);
    camera.lookAt(0, 0, 0);
    let last = performance.now(), longest = 0, done = false;
    const channel = new MessageChannel();
    channel.port1.onmessage = () => {
      const now = performance.now();
      longest = Math.max(longest, now - last);
      last = now;
      if (!done) channel.port2.postMessage(0);
    };
    channel.port2.postMessage(0);
    const start = performance.now();
    const markup = await drawIconSvg(scene, camera, request, { stroke: "#000000", cache: { model, pose: "null" } });
    done = true;
    channel.port1.close();
    return { milliseconds: Math.round(performance.now() - start), longestBlock: Math.round(longest), kilobytes: Math.round(markup.length / 1024) };
  };
  return { kind, triangles, cold: await run(1, 0.7, 0.5), cameraChange: await run(0.6, 1, 0.8) };
}
