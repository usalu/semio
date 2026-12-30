/** 🌘️ Screen-space ambient occlusion of a standing world frame: after the screen frame, its depth is drawn once more into a target, occlusion is sampled from it and multiplied onto the screen. The frame itself (anti-aliasing, stencil caps, glass, alpha) stays as it was drawn.
 *
 * 🧫️ Pinned by `🧫️fixtures/🌘️ambient-occlusion.json`.
 */
import { CustomBlending, DepthStencilFormat, DepthTexture, Matrix4, Mesh, NearestFilter, OneFactor, OrthographicCamera, PlaneGeometry, Scene, ShaderMaterial, SrcColorFactor, UnsignedInt248Type, Vector2, WebGLRenderTarget, ZeroFactor, type Camera, type WebGLRenderer } from "three";
import type { WorldBoundsV1 } from "../🔍️view-fit/🟦️.ts";

const RADIUS_OF_DIAGONAL = 0.015;
const SAME_CAMERA = 1e-7;
const SETTLE_MS = 150;

/** 📏️ How far a surface looks for occluders, in world units: a share of the scene's diagonal, none without a scene. */
export function world3dAmbientOcclusionRadiusV1(bounds: WorldBoundsV1 | null): number {
  return bounds ? Math.hypot(bounds[1][0] - bounds[0][0], bounds[1][1] - bounds[0][1], bounds[1][2] - bounds[0][2]) * RADIUS_OF_DIAGONAL : 0;
}

export type World3dCameraPoseV1 = { readonly matrixWorld: { readonly elements: ArrayLike<number> }; readonly projectionMatrix: { readonly elements: ArrayLike<number> } };

/** 🧘️ Whether a frame may be occluded: its camera is the one of the previous frame and nothing navigates. A camera that moved on its own gets `settled` once after resting. */
export function createWorld3dStillnessV1(settled: () => void, settleMs = SETTLE_MS) {
  let pose: number[] = [];
  let timer: ReturnType<typeof setTimeout> | undefined;
  const dispose = () => clearTimeout(timer);
  return {
    dispose,
    observe(camera: World3dCameraPoseV1, moving: boolean): boolean {
      const next = [...Array.from(camera.matrixWorld.elements), ...Array.from(camera.projectionMatrix.elements)];
      const moved = next.length !== pose.length || next.some((value, at) => Math.abs(value - pose[at]!) > SAME_CAMERA);
      pose = next;
      dispose();
      if (moved && !moving) timer = setTimeout(settled, settleMs);
      return !moved && !moving;
    },
  };
}

/** 🖌️ What the pass needs of a renderer. */
export type World3dOcclusionRendererV1 = {
  autoClear: boolean;
  readonly shadowMap: { autoUpdate: boolean; needsUpdate: boolean };
  getDrawingBufferSize(into: Vector2): Vector2;
  getRenderTarget(): unknown;
  setRenderTarget(target: never): void;
  render(scene: never, camera: never): void;
};

const VERTEX = `varying vec2 vUv;
void main() { vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }`;

const VIEW = `varying vec2 vUv;
uniform sampler2D depthMap;
uniform mat4 projectionInverse;
uniform vec2 size;
float sceneDepth(vec2 at) {
  return texture2D(depthMap, at).x;
}
vec3 viewAt(vec2 at, float depth) {
  vec4 point = projectionInverse * vec4(vec3(at, depth) * 2.0 - 1.0, 1.0);
  return point.xyz / point.w;
}`;

const OCCLUSION = `${VIEW}
uniform mat4 projection;
uniform float radius;
const int SAMPLES = 16;
vec3 slope(vec3 point, vec2 step) {
  vec2 aheadAt = vUv + step;
  vec2 behindAt = vUv - step;
  float aheadDepth = sceneDepth(aheadAt);
  float behindDepth = sceneDepth(behindAt);
  if (aheadDepth >= 1.0) {
    return behindDepth >= 1.0 ? vec3(0.0) : point - viewAt(behindAt, behindDepth);
  }
  vec3 ahead = viewAt(aheadAt, aheadDepth) - point;
  if (behindDepth >= 1.0) return ahead;
  vec3 behind = point - viewAt(behindAt, behindDepth);
  return abs(ahead.z) < abs(behind.z) ? ahead : behind;
}
void main() {
  gl_FragColor = vec4(1.0);
  float depth = sceneDepth(vUv);
  if (depth >= 1.0) return;
  vec3 point = viewAt(vUv, depth);
  vec3 normal = cross(slope(point, vec2(1.0 / size.x, 0.0)), slope(point, vec2(0.0, 1.0 / size.y)));
  float normalLength = dot(normal, normal);
  if (normalLength <= 0.0) return;
  normal *= inversesqrt(normalLength);
  float away = projection[3][3] == 0.0 ? -point.z : 1.0;
  float reach = min(radius * projection[1][1] * 0.5 * size.y / away, 0.06 * size.y);
  if (reach < 1.5) return;
  float turn = 6.2831853 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
  float blocked = 0.0;
  for (int i = 0; i < SAMPLES; i++) {
    float angle = float(i) * 2.3999632 + turn;
    vec2 at = vUv + vec2(cos(angle), sin(angle)) * sqrt((float(i) + 0.5) / float(SAMPLES)) * reach / size;
    float sampleDepth = sceneDepth(at);
    if (sampleDepth >= 1.0) continue;
    vec3 to = viewAt(at, sampleDepth) - point;
    float squared = dot(to, to);
    blocked += max(dot(to, normal) - radius * 0.05, 0.0) / sqrt(squared + 1e-6) * clamp(1.0 - squared / (radius * radius), 0.0, 1.0);
  }
  gl_FragColor = vec4(vec3(clamp(1.0 - 2.0 * blocked / float(SAMPLES), 0.35, 1.0)), 1.0);
}`;

const COMPOSITE = `${VIEW}
uniform sampler2D occlusionMap;
uniform float radius;
void main() {
  gl_FragColor = vec4(1.0);
  float depth = sceneDepth(vUv);
  if (depth >= 1.0) return;
  float viewDepth = viewAt(vUv, depth).z;
  float sum = 0.0;
  float weight = 0.0;
  for (int x = -2; x < 2; x++) {
    for (int y = -2; y < 2; y++) {
      vec2 at = vUv + (vec2(float(x), float(y)) + 0.5) / size;
      float sampleDepth = sceneDepth(at);
      if (sampleDepth >= 1.0) continue;
      float alike = max(1.0 - abs(viewAt(at, sampleDepth).z - viewDepth) / (radius * 0.5 + 1e-6), 0.001);
      sum += texture2D(occlusionMap, at).x * alike;
      weight += alike;
    }
  }
  gl_FragColor = vec4(vec3(sum / weight), 1.0);
}`;

type Kit = ReturnType<typeof createKit>;

function createKit(width: number, height: number) {
  const sampled = { minFilter: NearestFilter, magFilter: NearestFilter };
  const depthTexture = new DepthTexture(width, height, UnsignedInt248Type);
  depthTexture.format = DepthStencilFormat;
  const depth = new WebGLRenderTarget(width, height, { ...sampled, depthTexture, stencilBuffer: true });
  const occlusion = new WebGLRenderTarget(width, height, { ...sampled, depthBuffer: false });
  const view = () => ({ depthMap: { value: depthTexture }, projectionInverse: { value: new Matrix4() }, size: { value: new Vector2() }, radius: { value: 0 } });
  const quiet = { vertexShader: VERTEX, depthTest: false, depthWrite: false, toneMapped: false };
  const sample = new ShaderMaterial({ ...quiet, fragmentShader: OCCLUSION, uniforms: { ...view(), projection: { value: new Matrix4() } } });
  const composite = new ShaderMaterial({
    ...quiet,
    fragmentShader: COMPOSITE,
    uniforms: { ...view(), occlusionMap: { value: occlusion.texture } },
    transparent: true,
    blending: CustomBlending,
    blendSrc: ZeroFactor,
    blendDst: SrcColorFactor,
    blendSrcAlpha: ZeroFactor,
    blendDstAlpha: OneFactor,
  });
  const geometry = new PlaneGeometry(2, 2);
  const screen = (material: ShaderMaterial) => {
    const scene = new Scene();
    const quad = new Mesh(geometry, material);
    quad.frustumCulled = false;
    scene.add(quad);
    return scene;
  };
  return { depth, occlusion, sample, composite, geometry, sampling: screen(sample), compositing: screen(composite), camera: new OrthographicCamera(-1, 1, 1, -1, 0, 1) };
}

/** 🌘️ The pass of one canvas; it allocates on first use and follows the drawing buffer's size. */
export function createWorld3dAmbientOcclusionPassV1() {
  let kit: Kit | null = null;
  const size = new Vector2();
  return {
    apply(renderer: World3dOcclusionRendererV1, scene: object, camera: object, radius: number): void {
      const gl = renderer as unknown as WebGLRenderer;
      const lens = camera as Camera;
      gl.getDrawingBufferSize(size);
      if (size.x < 1 || size.y < 1) return;
      kit ??= createKit(size.x, size.y);
      kit.depth.setSize(size.x, size.y);
      kit.occlusion.setSize(size.x, size.y);
      for (const material of [kit.sample, kit.composite]) {
        material.uniforms.size!.value.copy(size);
        material.uniforms.radius!.value = radius;
        material.uniforms.projectionInverse!.value.copy(lens.projectionMatrixInverse);
      }
      kit.sample.uniforms.projection!.value.copy(lens.projectionMatrix);
      const { autoClear } = gl;
      const { autoUpdate, needsUpdate } = gl.shadowMap;
      const target = gl.getRenderTarget();
      gl.shadowMap.autoUpdate = false;
      gl.shadowMap.needsUpdate = false;
      gl.autoClear = true;
      gl.setRenderTarget(kit.depth);
      gl.render(scene as Scene, lens);
      gl.setRenderTarget(kit.occlusion);
      gl.render(kit.sampling, kit.camera);
      gl.autoClear = false;
      gl.setRenderTarget(target);
      gl.render(kit.compositing, kit.camera);
      gl.autoClear = autoClear;
      gl.shadowMap.autoUpdate = autoUpdate;
      gl.shadowMap.needsUpdate = needsUpdate;
    },
    dispose(): void {
      if (!kit) return;
      kit.depth.depthTexture?.dispose();
      for (const owned of [kit.depth, kit.occlusion, kit.sample, kit.composite, kit.geometry]) owned.dispose();
      kit = null;
    },
  };
}
