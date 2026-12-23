/** ⏱️ Browser side of the React drawing exporter benchmark: spheres, boxes and pins, cold, warm and after a camera change. */
import * as THREE from "three";
import { drawIconSvg } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";
import { buildScene, type SceneKind } from "./drawing-scenes.ts";

export async function measure(kind: SceneKind, triangles: number, fillStyle: "flat" | "shaded", repeats: number) {
  const request = { assetUrl: "benchmark.glb", format: "svg" as const, width: 512, height: 512, camera: { position: [1, 1, 1] as const, target: [0, 0, 0] as const, up: [0, 0, 1] as const, zoom: 1, projection: "orthographic" as const }, lights: { ambientIntensity: 0.5, ambientColor: "#ffffff", sunAzimuth: 30, sunElevation: 45, sunIntensity: 1, sunColor: "#ffffff" }, drawing: { fillStyle } };
  const run = async (scene: THREE.Scene, model: THREE.Group, radius: number, x: number, y: number, z: number) => {
    const camera = new THREE.OrthographicCamera(-radius, radius, radius, -radius, 0.1, radius * 10);
    camera.position.set(x, y, z).normalize().multiplyScalar(radius * 3);
    camera.up.set(0, 0, 1);
    camera.lookAt(0, 0, 0);
    let last = performance.now(), longest = 0, moment = 0, done = false;
    const channel = new MessageChannel();
    channel.port1.onmessage = () => {
      const now = performance.now();
      if (now - last > longest) [longest, moment] = [now - last, last];
      last = now;
      if (!done) channel.port2.postMessage(0);
    };
    channel.port2.postMessage(0);
    const start = performance.now();
    const markup = await drawIconSvg(scene, camera, request, { stroke: "#000000", cache: { model, pose: "null" } });
    const milliseconds = Math.round(performance.now() - start);
    await new Promise((resolve) => setTimeout(resolve));
    done = true;
    channel.port1.close();
    return { milliseconds, longest: Math.round(longest), moment: Math.round(moment - start), kilobytes: Math.round(markup.length / 1024) };
  };
  const first: number[] = [], camera: number[] = [];
  const blocks: string[] = [];
  let kilobytes = 0;
  for (let repeat = 0; repeat < repeats; repeat++) {
    const model = buildScene(kind, triangles);
    const scene = new THREE.Scene().add(model);
    const radius = new THREE.Box3().setFromObject(model).getBoundingSphere(new THREE.Sphere()).radius;
    const fresh = await run(scene, model, radius, 1, 0.7, 0.5);
    const moved = await run(scene, model, radius, 0.6, 1, 0.8);
    first.push(fresh.milliseconds);
    camera.push(moved.milliseconds);
    for (const { longest, moment } of [fresh, moved]) blocks.push(`${longest}@${moment}`);
    kilobytes = fresh.kilobytes;
  }
  return { kind, fillStyle, triangles, first, camera, blocks, kilobytes };
}
