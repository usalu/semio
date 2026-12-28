/** 🏞️ The rooms and skies image-based light is prefiltered from, built in the page so nothing is downloaded. Z is up.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | view-environment}.
 */
import { BackSide, Mesh, RoomEnvironment, ShaderMaterial, SphereGeometry, ThreeSceneGraph, Vector3 } from "@semio-tech/ui-react";

export type WorldImageLighting = "studio" | "outdoor" | "neutral";

const DOME_VERTEX = "varying vec3 vDirection; void main() { vDirection = position; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }";
const DOME_FRAGMENT = `uniform vec3 zenith; uniform vec3 horizon; uniform vec3 ground; uniform vec3 sun; uniform float sunStrength; varying vec3 vDirection;
void main() {
  vec3 direction = normalize(vDirection);
  vec3 color = direction.z >= 0.0 ? mix(horizon, zenith, pow(direction.z, 0.6)) : mix(horizon, ground, pow(-direction.z, 0.4));
  color += vec3(1.0, 0.93, 0.8) * sunStrength * pow(max(dot(direction, sun), 0.0), 600.0);
  gl_FragColor = vec4(color, 1.0);
}`;

const dome = (zenith: readonly number[], horizon: readonly number[], ground: readonly number[], sunStrength: number): Mesh => {
  const vector = (value: readonly number[]) => new Vector3(value[0], value[1], value[2]);
  const material = new ShaderMaterial({ side: BackSide, depthWrite: false, vertexShader: DOME_VERTEX, fragmentShader: DOME_FRAGMENT, uniforms: { zenith: { value: vector(zenith) }, horizon: { value: vector(horizon) }, ground: { value: vector(ground) }, sun: { value: new Vector3(0.5, -0.4, 0.75).normalize() }, sunStrength: { value: sunStrength } } });
  return new Mesh(new SphereGeometry(10, 32, 16), material);
};

/** 🏗️ The scene one lighting is captured from, and the function that frees it. */
export function worldLightingScene(lighting: WorldImageLighting): { readonly scene: InstanceType<typeof ThreeSceneGraph>; readonly dispose: () => void } {
  const scene = new ThreeSceneGraph();
  if (lighting === "studio") {
    const room = new RoomEnvironment();
    room.rotation.x = Math.PI / 2;
    scene.add(room);
    return { scene, dispose: () => room.dispose() };
  }
  const mesh = lighting === "outdoor" ? dome([0.22, 0.42, 0.85], [0.75, 0.82, 0.9], [0.22, 0.19, 0.16], 40) : dome([1, 1, 1], [0.72, 0.72, 0.72], [0.35, 0.35, 0.35], 0);
  scene.add(mesh);
  return {
    scene,
    dispose: () => {
      mesh.geometry.dispose();
      (mesh.material as ShaderMaterial).dispose();
    },
  };
}

