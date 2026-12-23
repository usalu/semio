/** 🧬️ Draws many scenes and styles and stores or compares the SVG byte by byte: `bun drawing-identity.ts write|check <folder> [filter]`. */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as THREE from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { drawIconSvg } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";
import { buildScene, type SceneKind } from "./drawing-scenes.ts";

const [mode, folder, filter = ""] = process.argv.slice(2);
if (!folder || (mode !== "write" && mode !== "check")) throw new Error("usage: write|check <folder> [filter]");
mkdirSync(folder, { recursive: true });
const root = join(import.meta.dir, "../../../../../../..");
const gltf = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧊️gltf";
const models: Record<string, string> = { house: `${gltf}/🏠️house/🏠️house.glb`, components: `${gltf}/🪑️components/🪑️components.glb`, metabolism: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🖼️assets/🌱️metabolism/🏙️metabolism-model/🧊️.glb" };
const scenes: [string, () => Promise<THREE.Group> | THREE.Group][] = (
  [["sphere", 3000], ["sphere", 100_000], ["boxes", 3000], ["boxes", 100_000], ["pins", 3000], ["pins", 100_000], ["field", 10_000], ["crossing", 3000], ["crossing", 12_000], ["glass", 3000], ["slabs", 0]] as [SceneKind, number][]
).map(([kind, triangles]) => [`${kind}-${triangles}`, () => buildScene(kind, triangles)]);
for (const [name, path] of Object.entries(models)) {
  scenes.push([name, async () => {
    const bytes = readFileSync(join(root, path));
    const { scene } = await new GLTFLoader().parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer, "");
    scene.rotation.x = Math.PI / 2;
    return scene;
  }]);
}
const styles: Record<string, object> = {
  shaded: {}, flat: { fillStyle: "flat", hiddenLines: true, outlineLines: true }, tones: { fillStyle: "tones", fillTones: 4, visibleLines: false }, eased: { lineEasing: 3, intersectionLines: false, creaseAngle: 60, outlineLines: true, fill: false },
};
const cuts: Record<string, string> = { "cut-solid": "solid", "cut-cross": "cross" };
let failures = 0, drawn = 0;
for (const [name, build] of scenes) {
  if (!name.includes(filter)) continue;
  let model: THREE.Group;
  try {
    model = await build();
  } catch (error) {
    console.log(name, "not loaded:", String(error).slice(0, 200));
    failures++;
    continue;
  }
  const scene = new THREE.Scene().add(model);
  scene.updateMatrixWorld(true);
  const sphere = new THREE.Box3().setFromObject(model).getBoundingSphere(new THREE.Sphere());
  const { radius, center } = sphere;
  for (const projection of ["orthographic", "perspective"] as const) {
    const camera = projection === "orthographic" ? new THREE.OrthographicCamera(-radius, radius, radius, -radius, 0.1, radius * 10) : new THREE.PerspectiveCamera(projection === "perspective" ? 45 : 1, 4 / 3, radius / 50, radius * 10);
    camera.up.set(0, 0, 1);
    camera.position.set(1, 0.7, 0.5).normalize().multiplyScalar(radius * (projection === "perspective" ? 1.9 : 3)).add(center);
    camera.lookAt(center);
    for (const [style, drawing] of [...Object.entries(styles), ...Object.keys(cuts).map((cut) => [cut, {}] as const)]) {
      if (name.endsWith("100000") && (projection === "perspective") !== (style === "flat")) continue;
      const request = { assetUrl: "x.glb", format: "svg" as const, width: 800, height: 600, background: "#ffffff", camera: { position: [1, 1, 1] as const, target: [0, 0, 0] as const, up: [0, 0, 1] as const, zoom: 1, projection }, lights: { ambientIntensity: 0.5, ambientColor: "#ffffff", sunAzimuth: 30, sunElevation: 45, sunIntensity: 0.8, sunColor: "#ffffff" }, drawing, ...(cuts[style] ? { section: { origin: [center.x, center.y, center.z + radius * 0.071] as const, normal: [0.02, 0.01, 1] as const, hatch: cuts[style] } } : {}) };
      const file = join(folder, `${name}-${projection}-${style}.svg`);
      let markup: string;
      try {
        markup = await drawIconSvg(scene, camera, request as never, { stroke: "#000000", cache: { model, pose: projection } });
      } catch (error) {
        markup = `error ${String(error)}`;
      }
      drawn++;
      if (mode === "write") {
        writeFileSync(file, markup);
        if (markup.startsWith("error")) console.log(file, markup);
      } else if (!existsSync(file) || readFileSync(file, "utf8") !== markup) {
        failures++;
        writeFileSync(file.replace(/\.svg$/, ".changed.svg"), markup);
        console.log("differs", name, projection, style);
      }
    }
  }
}
console.log(`${mode} ${drawn} drawings, ${failures} failures`);
process.exit(failures ? 1 : 0);
