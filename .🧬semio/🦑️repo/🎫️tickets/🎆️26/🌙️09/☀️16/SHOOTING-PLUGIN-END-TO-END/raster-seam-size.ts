/** 📏️ Time, size and longest step of the backings of a shaded sphere. */
import { JSDOM } from "jsdom";
import { BoxGeometry, Mesh, MeshStandardMaterial, Scene, SphereGeometry } from "three";
import { buildIconCamera } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx";
import { drawIconSvg } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";
import { Regions } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🗺️fill-regions/🟦️.ts";

void JSDOM;
const longest: Record<string, number> = {};

const methods = Regions.prototype as never as Record<string, (...values: unknown[]) => unknown>;
for (const name of ["adjoin", "rim", "walk", "closeRim", "finish", "finishBackings", "startLayer", "publish"]) {
  const original = methods[name]!;
  methods[name] = function (this: unknown, ...values: unknown[]) {
    const start = performance.now();
    const result = original.apply(this, values);
    longest[`call ${name}`] = Math.max(longest[`call ${name}`] ?? 0, performance.now() - start);
    return result;
  };
}
const step = Regions.prototype.step;
Regions.prototype.step = function (this: Regions) {
  const phase = (this as never as { phase: string }).phase;
  const start = performance.now();
  const result = step.call(this);
  longest[phase] = Math.max(longest[phase] ?? 0, performance.now() - start);
  return result;
};
const lights = { ambientIntensity: 0.3, ambientColor: "#ffffff", sunAzimuth: -60, sunElevation: 40, sunIntensity: 0.8, sunColor: "#ffffff" };
for (const [width, height] of [[32, 32], [100, 100], [320, 160]] as const) {
  const scene = new Scene().add(new Mesh(new SphereGeometry(1.5, width, height), new MeshStandardMaterial({ color: "#6090c0" }))) as Scene;
  for (const lines of [true, false]) {
    const request = { assetUrl: "s.glb", format: "svg" as const, width: 800, height: 600, camera: { projection: "orthographic" as const, position: [4, -5, 3] as [number, number, number], target: [0, 0, 0] as [number, number, number], up: [0, 0, 1] as [number, number, number], zoom: 150 }, lights, drawing: { background: false, visibleLines: lines, outlineLines: true } };
    const markup = await drawIconSvg(scene, buildIconCamera(request), request, { stroke: "#000000" });
    const backings = markup.match(/<path [^>]*data-role="backing"[^>]*\/>/g) ?? [];
    const size = backings.reduce((sum, path) => sum + path.length, 0);
    console.log("triangles", 2 * width * (height - 1), "lines", lines, "markup", markup.length - size, "backings", backings.length, "+", size, `${((100 * size) / (markup.length - size)).toFixed(1)}%`);
  }
}
for (const name of Object.keys(longest)) longest[name] = Math.round(longest[name]! * 10) / 10;
console.log("longest step ms by entry phase", JSON.stringify(longest));
