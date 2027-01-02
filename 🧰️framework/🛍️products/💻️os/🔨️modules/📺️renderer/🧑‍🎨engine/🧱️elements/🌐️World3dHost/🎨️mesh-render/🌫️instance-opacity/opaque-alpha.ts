import type { Material } from "three";

type FadeHook = Pick<Material, "onBeforeCompile" | "customProgramCacheKey">;
type MaskFade = FadeHook & { readonly authoredOpacity: number };
const opaqueSources = new WeakSet<Material>();
const maskSources = new WeakSet<Material>();
const uniformFades = new WeakMap<Material, FadeHook>();
const maskFades = new WeakMap<Material, MaskFade>();
const mapFragment = "#include <map_fragment>";
const alphaMapFragment = "#include <alphamap_fragment>";
const alphaTestFragment = "#include <alphatest_fragment>";

/** 🫧️ Records that an owned material was authored with opaque coverage. */
export function markWorldOpaqueAlpha(material: Material): void {
  opaqueSources.add(material);
}

/** 🎭️ Records that an owned material was authored with binary mask coverage. */
export function markWorldMaskAlpha(material: Material): void {
  maskSources.add(material);
}

/** 🔏️ Whether the loader confirmed an authored mask, including cutoff zero. */
export function worldHasMaskAlpha(material: Material): boolean {
  return maskSources.has(material);
}

function currentHook<T extends FadeHook>(material: Material, hook: T | undefined): hook is T {
  return hook !== undefined && hook.onBeforeCompile === material.onBeforeCompile && hook.customProgramCacheKey === material.customProgramCacheKey;
}

function preserveWorldMaskFade(source: Material, faded: Material, instanceOpacity: number): void {
  const prior = maskFades.get(source);
  const inherited = currentHook(source, prior);
  if (source.transparent && !inherited) return;
  markWorldMaskAlpha(faded);
  const opacity = (inherited ? source.opacity : 1) * instanceOpacity;
  if (opacity === 1) return;
  const authoredOpacity = inherited ? prior.authoredOpacity : source.opacity;
  faded.opacity = opacity;
  faded.transparent = true;
  faded.depthWrite = false;
  const installed = maskFades.get(faded);
  if (currentHook(faded, installed) && installed.authoredOpacity === authoredOpacity) return;
  const previous = faded.onBeforeCompile;
  const cacheKey = faded.customProgramCacheKey();
  faded.onBeforeCompile = function (shader, renderer) {
    previous.call(this, shader, renderer);
    const inheritedUniform = shader.uniforms.worldMaskAuthoredOpacity;
    if (inheritedUniform) {
      inheritedUniform.value = authoredOpacity;
      return;
    }
    shader.uniforms.worldMaskAuthoredOpacity = { value: authoredOpacity };
    shader.fragmentShader = "uniform float worldMaskAuthoredOpacity;\n" + shader.fragmentShader
      .replace(mapFragment, `diffuseColor.a = worldMaskAuthoredOpacity;\n${mapFragment}`)
      .replace(alphaTestFragment, `${alphaTestFragment}\n diffuseColor.a = opacity;`);
  };
  faded.customProgramCacheKey = () => `${cacheKey}:world-mask-alpha-fade`;
  maskFades.set(faded, { onBeforeCompile: faded.onBeforeCompile, customProgramCacheKey: faded.customProgramCacheKey, authoredOpacity });
  faded.needsUpdate = true;
}

/** 🎨️ Keeps authored opaque or binary coverage when an owned WebGL material receives a translucent instance fade. */
export function preserveWorldOpaqueAlphaFade(source: Material, faded: Material, instanceOpacity: number): void {
  if (source.alphaHash || source.alphaToCoverage) return;
  if (faded.type !== "MeshBasicMaterial" && faded.type !== "MeshStandardMaterial" && faded.type !== "MeshPhysicalMaterial") return;
  if (!Number.isFinite(instanceOpacity) || instanceOpacity < 0 || instanceOpacity > 1) return;
  if (worldHasMaskAlpha(source)) {
    preserveWorldMaskFade(source, faded, instanceOpacity);
    return;
  }
  if (!opaqueSources.has(source) || source.alphaTest !== 0) return;
  const inherited = worldHasUniformOpaqueFade(source);
  if (source.transparent && !inherited) return;
  markWorldOpaqueAlpha(faded);
  faded.opacity = (inherited ? source.opacity : 1) * instanceOpacity;
  faded.transparent = faded.opacity < 1;
  faded.depthWrite = !faded.transparent && source.depthWrite;
  if (!faded.transparent || worldHasUniformOpaqueFade(faded)) return;
  const previous = faded.onBeforeCompile;
  const cacheKey = faded.customProgramCacheKey();
  faded.onBeforeCompile = function (shader, renderer) {
    previous.call(this, shader, renderer);
    shader.fragmentShader = shader.fragmentShader.replace(alphaMapFragment, `${alphaMapFragment}\n diffuseColor.a = opacity;`);
  };
  faded.customProgramCacheKey = () => `${cacheKey}:world-opaque-alpha-fade`;
  uniformFades.set(faded, { onBeforeCompile: faded.onBeforeCompile, customProgramCacheKey: faded.customProgramCacheKey });
  faded.needsUpdate = true;
}

/** 🔏️ Whether the installed coverage hook yields uniform opacity, including a zero-cutoff mask. */
export function worldHasUniformOpaqueFade(material: Material): boolean {
  return currentHook(material, uniformFades.get(material)) || (material.alphaTest === 0 && currentHook(material, maskFades.get(material)));
}
