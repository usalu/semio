/** 🚪️ Native JSON member lowering with canonical semantic models. */
import type {GltfListDelta,GltfListRemoval,GltfListInsertion,GltfListRelocation,GltfAttribute,GltfTouchedRegion,GltfDiffDerivation,GltfJsonPresence,GltfModified,GltfAdded,GltfCollectionDiff,GltfAssetDiff,GltfSceneDiff,GltfNodeDiff,GltfMeshDiff,GltfAccessorDiff,GltfMaterialDiff,GltfBufferDiff,GltfScenesDiff,GltfNodesDiff,GltfMeshesDiff,GltfAccessorsDiff,GltfMaterialsDiff,GltfBuffersDiff,GltfBufferViewsDiff,GltfBufferBytesDiff,GltfTexturesDiff,GltfImagesDiff,GltfSamplersDiff,GltfSkinsDiff,GltfAnimationsDiff,GltfCamerasDiff,GltfDiff,GltfApplyPhase,GltfPrimitiveDiff,GltfTextureDiff,GltfImageDiff,GltfBufferViewDiff,GltfSkinDiff,GltfAnimationDiff} from "../../../🧬️schema/🔺️diff/🟦️.ts";
export type * from "../../../🧬️schema/🔺️diff/🟦️.ts";
import type {Binary64} from "@semio-tech/framework/value/ieee754";
/** 🔺️ GltfDiff twin: the sparse per-field diff with index-keyed collection triples and no full-replace `snapshot` slot,
 * member for member as `🦀️.rs` writes it, the readers that decode it, and the adjacently tagged phase wire every
 * mutation leaf shares.
 * @see ./🔣️.json
 * @see ./🦀️.rs */
import {
  gltfWireArray,
  gltfWireBoolean,
  gltfWireByte,
  gltfWireIndex,
  gltfWireLiteral,
  gltfWireNullable,
  gltfWireNumber,
  gltfWireObject,
  gltfWireOptional,
  gltfWireRequired,
  gltfWireString,
  gltfWireTagged,
  gltfWireTuple,
  parseGltfAccessorType,
  parseGltfAlphaMode,
  parseGltfAnimation,
  parseGltfBuffer,
  parseGltfBufferView,
  parseGltfCamera,
  parseGltfComponentType,
  parseGltfImage,
  parseGltfJson,
  parseGltfMaterial,
  parseGltfMesh,
  parseGltfNode,
  parseGltfNormalTextureInfo,
  parseGltfOcclusionTextureInfo,
  parseGltfPbrMetallicRoughness,
  parseGltfPrimitive,
  parseGltfSampler,
  parseGltfScene,
  parseGltfSkin,
  parseGltfSourceForm,
  parseGltfSparseAccessor,
  parseGltfTexture,
  parseGltfTextureInfo,
  parseGltfAccessor,
  parseGltfAnimationChannel,
  parseGltfAnimationSampler,
  parseGltfMorphTarget,
  type GltfAccessor,
  type GltfAccessorType,
  type GltfAlphaMode,
  type GltfAnimation,
  type GltfBuffer,
  type GltfBufferView,
  type GltfCamera,
  type GltfComponentType,
  type GltfImage,
  type GltfJson,
  type GltfMaterial,
  type GltfMesh,
  type GltfNode,
  type GltfNormalTextureInfo,
  type GltfOcclusionTextureInfo,
  type GltfPbrMetallicRoughness,
  type GltfPrimitive,
  type GltfSampler,
  type GltfScene,
  type GltfSkin,
  type GltfSourceForm,
  type GltfSparseAccessor,
  type GltfTexture,
  type GltfTextureInfo,
  type GltfWireReader,
} from "../📸️snapshot/🔣️json/🟦️.ts";
//#endregion 🧾️Records

//#region 📥️Parsers
export const parseGltfTouchedRegion = gltfWireLiteral("asset", "scene", "scenes", "nodes", "meshes", "accessors", "bufferViews", "buffers", "bufferBytes", "materials", "textures", "images", "samplers", "skins", "animations", "cameras", "extensionsUsed", "extensionsRequired", "extensions", "extras", "sourceForm", "omittedOpaqueGlbChunks");
export const parseGltfJsonPresence = gltfWireTagged<GltfJsonPresence, "state">("state", {
  absent: gltfWireObject<{ state: "absent" }>({ state: gltfWireRequired(gltfWireLiteral("absent")) }),
  present: gltfWireObject<{ state: "present"; value: GltfJson }>({ state: gltfWireRequired(gltfWireLiteral("present")), value: gltfWireRequired(parseGltfJson) }),
});
const presence = gltfWireOptional(parseGltfJsonPresence);
const nullableName = gltfWireOptional(gltfWireNullable(gltfWireString));
const nullableIndex = gltfWireOptional(gltfWireNullable(gltfWireIndex));
const indices = gltfWireOptional(gltfWireArray(gltfWireIndex));
const numbers = gltfWireOptional(gltfWireArray(gltfWireNumber));
const vector3 = gltfWireTuple(gltfWireNumber, gltfWireNumber, gltfWireNumber);
const vector4 = gltfWireTuple(gltfWireNumber, gltfWireNumber, gltfWireNumber, gltfWireNumber);
const collection = <T, D>(item: GltfWireReader<T>, diff: GltfWireReader<D>): GltfWireReader<GltfCollectionDiff<T, D>> =>
  gltfWireObject<GltfCollectionDiff<T, D>>({
    removed: indices,
    modified: gltfWireOptional(gltfWireArray(gltfWireObject<GltfModified<D>>({ index: gltfWireRequired(gltfWireIndex), diff: gltfWireRequired(diff) }))),
    added: gltfWireOptional(gltfWireArray(gltfWireObject<GltfAdded<T>>({ index: gltfWireRequired(gltfWireIndex), item: gltfWireRequired(item) }))),
    amended: gltfWireOptional(gltfWireArray(gltfWireObject<GltfModified<D>>({ index: gltfWireRequired(gltfWireIndex), diff: gltfWireRequired(diff) }))),
  });

export const parseGltfAttribute = gltfWireObject<GltfAttribute>({ semantic: gltfWireRequired(gltfWireString), accessor: gltfWireRequired(gltfWireIndex) });
const listDelta = <K, R>(id: GltfWireReader<K>, row: GltfWireReader<R>): GltfWireReader<GltfListDelta<K, R>> =>
  gltfWireObject<GltfListDelta<K, R>>({
    removed: gltfWireOptional(gltfWireArray(gltfWireObject<GltfListRemoval<K>>({ id: gltfWireRequired(id), index: gltfWireRequired(gltfWireIndex) }))),
    inserted: gltfWireOptional(gltfWireArray(gltfWireObject<GltfListInsertion<R>>({ index: gltfWireRequired(gltfWireIndex), row: gltfWireRequired(row) }))),
    moved: gltfWireOptional(gltfWireArray(gltfWireObject<GltfListRelocation<K>>({ id: gltfWireRequired(id), from: gltfWireRequired(gltfWireIndex), to: gltfWireRequired(gltfWireIndex) }))),
  });
export const parseGltfRefsDelta = listDelta(gltfWireIndex, gltfWireIndex);
export const parseGltfStringsDelta = listDelta(gltfWireString, gltfWireString);
export const parseGltfAttributesDelta = listDelta(gltfWireString, parseGltfAttribute);
export const parseGltfTargetsDelta = listDelta(gltfWireString, parseGltfMorphTarget);
export const parseGltfChannelsDelta = listDelta(gltfWireString, parseGltfAnimationChannel);
export const parseGltfAnimationSamplersDelta = listDelta(gltfWireString, parseGltfAnimationSampler);
export const parseGltfAssetDiff = gltfWireObject<GltfAssetDiff>({
  version: gltfWireOptional(gltfWireString),
  generator: nullableName,
  copyright: nullableName,
  minVersion: nullableName,
  extensions: presence,
  extras: presence,
});
export const parseGltfSceneDiff = gltfWireObject<GltfSceneDiff>({ nodes: gltfWireOptional(parseGltfRefsDelta), name: nullableName, extensions: presence, extras: presence });
export const parseGltfNodeDiff = gltfWireObject<GltfNodeDiff>({
  children: gltfWireOptional(parseGltfRefsDelta),
  mesh: nullableIndex,
  camera: nullableIndex,
  skin: nullableIndex,
  matrix: gltfWireOptional(gltfWireNullable(gltfWireArray(gltfWireNumber, 16))),
  translation: gltfWireOptional(gltfWireNullable(vector3)),
  rotation: gltfWireOptional(gltfWireNullable(vector4)),
  scale: gltfWireOptional(gltfWireNullable(vector3)),
  weights: numbers,
  name: nullableName,
  extensions: presence,
  extras: presence,
});
export const parseGltfPrimitiveDiff = gltfWireObject<GltfPrimitiveDiff>({ attributes: gltfWireOptional(parseGltfAttributesDelta), indices: nullableIndex, material: nullableIndex, mode: nullableIndex, targets: gltfWireOptional(parseGltfTargetsDelta), extensions: presence, extras: presence });
export const parseGltfTextureDiff = gltfWireObject<GltfTextureDiff>({ sampler: nullableIndex, source: nullableIndex, name: nullableName, extensions: presence, extras: presence });
export const parseGltfImageDiff = gltfWireObject<GltfImageDiff>({ uri: nullableName, mimeType: nullableName, bufferView: nullableIndex, name: nullableName, extensions: presence, extras: presence });
export const parseGltfBufferViewDiff = gltfWireObject<GltfBufferViewDiff>({ buffer: gltfWireOptional(gltfWireIndex), byteOffset: gltfWireOptional(gltfWireIndex), byteLength: gltfWireOptional(gltfWireIndex), byteStride: nullableIndex, target: nullableIndex, name: nullableName, extensions: presence, extras: presence });
export const parseGltfSkinDiff = gltfWireObject<GltfSkinDiff>({ inverseBindMatrices: nullableIndex, skeleton: nullableIndex, joints: gltfWireOptional(parseGltfRefsDelta), name: nullableName, extensions: presence, extras: presence });
export const parseGltfAnimationDiff = gltfWireObject<GltfAnimationDiff>({ channels: gltfWireOptional(parseGltfChannelsDelta), samplers: gltfWireOptional(parseGltfAnimationSamplersDelta), name: nullableName, extensions: presence, extras: presence });
export const parseGltfPrimitivesDiff = collection(parseGltfPrimitive, parseGltfPrimitiveDiff);
export const parseGltfMeshDiff = gltfWireObject<GltfMeshDiff>({ primitives: gltfWireOptional(parseGltfPrimitivesDiff), weights: numbers, name: nullableName, extensions: presence, extras: presence });
export const parseGltfAccessorDiff = gltfWireObject<GltfAccessorDiff>({
  bufferView: nullableIndex,
  byteOffset: gltfWireOptional(gltfWireIndex),
  componentType: gltfWireOptional(parseGltfComponentType),
  normalized: gltfWireOptional(gltfWireBoolean),
  count: gltfWireOptional(gltfWireIndex),
  kind: gltfWireOptional(parseGltfAccessorType),
  max: gltfWireOptional(gltfWireNullable(gltfWireArray(gltfWireNumber))),
  min: gltfWireOptional(gltfWireNullable(gltfWireArray(gltfWireNumber))),
  sparse: gltfWireOptional(gltfWireNullable(parseGltfSparseAccessor)),
  name: nullableName,
  extensions: presence,
  extras: presence,
});
export const parseGltfMaterialDiff = gltfWireObject<GltfMaterialDiff>({
  name: nullableName,
  pbrMetallicRoughness: gltfWireOptional(gltfWireNullable(parseGltfPbrMetallicRoughness)),
  normalTexture: gltfWireOptional(gltfWireNullable(parseGltfNormalTextureInfo)),
  occlusionTexture: gltfWireOptional(gltfWireNullable(parseGltfOcclusionTextureInfo)),
  emissiveTexture: gltfWireOptional(gltfWireNullable(parseGltfTextureInfo)),
  emissiveFactor: gltfWireOptional(vector3),
  alphaMode: gltfWireOptional(parseGltfAlphaMode),
  alphaCutoff: gltfWireOptional(gltfWireNumber),
  doubleSided: gltfWireOptional(gltfWireBoolean),
  extensions: presence,
  extras: presence,
});
export const parseGltfBufferDiff = gltfWireObject<GltfBufferDiff>({ byteLength: gltfWireOptional(gltfWireIndex), uri: nullableName, name: nullableName, extensions: presence, extras: presence });
export const parseGltfScenesDiff = collection(parseGltfScene, parseGltfSceneDiff);
export const parseGltfNodesDiff = collection(parseGltfNode, parseGltfNodeDiff);
export const parseGltfMeshesDiff = collection(parseGltfMesh, parseGltfMeshDiff);
export const parseGltfAccessorsDiff = collection(parseGltfAccessor, parseGltfAccessorDiff);
export const parseGltfMaterialsDiff = collection(parseGltfMaterial, parseGltfMaterialDiff);
export const parseGltfBuffersDiff = collection(parseGltfBuffer, parseGltfBufferDiff);
export const parseGltfBufferViewsDiff = collection(parseGltfBufferView, parseGltfBufferViewDiff);
export const parseGltfBufferBytesDiff = collection(gltfWireArray(gltfWireByte), gltfWireArray(gltfWireByte));
export const parseGltfTexturesDiff = collection(parseGltfTexture, parseGltfTextureDiff);
export const parseGltfImagesDiff = collection(parseGltfImage, parseGltfImageDiff);
export const parseGltfSamplersDiff = collection(parseGltfSampler, parseGltfSampler);
export const parseGltfSkinsDiff = collection(parseGltfSkin, parseGltfSkinDiff);
export const parseGltfAnimationsDiff = collection(parseGltfAnimation, parseGltfAnimationDiff);
export const parseGltfCamerasDiff = collection(parseGltfCamera, parseGltfCamera);
export const parseGltfDiff = gltfWireObject<GltfDiff>({
  asset: gltfWireOptional(parseGltfAssetDiff),
  scene: nullableIndex,
  scenes: gltfWireOptional(parseGltfScenesDiff),
  nodes: gltfWireOptional(parseGltfNodesDiff),
  meshes: gltfWireOptional(parseGltfMeshesDiff),
  accessors: gltfWireOptional(parseGltfAccessorsDiff),
  bufferViews: gltfWireOptional(parseGltfBufferViewsDiff),
  buffers: gltfWireOptional(parseGltfBuffersDiff),
  bufferBytes: gltfWireOptional(parseGltfBufferBytesDiff),
  materials: gltfWireOptional(parseGltfMaterialsDiff),
  textures: gltfWireOptional(parseGltfTexturesDiff),
  images: gltfWireOptional(parseGltfImagesDiff),
  samplers: gltfWireOptional(parseGltfSamplersDiff),
  skins: gltfWireOptional(parseGltfSkinsDiff),
  animations: gltfWireOptional(parseGltfAnimationsDiff),
  cameras: gltfWireOptional(parseGltfCamerasDiff),
  extensionsUsed: gltfWireOptional(parseGltfStringsDelta),
  extensionsRequired: gltfWireOptional(parseGltfStringsDelta),
  extensions: presence,
  extras: presence,
  sourceForm: gltfWireOptional(parseGltfSourceForm),
  omittedOpaqueGlbChunks: gltfWireOptional(gltfWireBoolean),
});
export const parseGltfDiffDerivation = gltfWireObject<GltfDiffDerivation>({
  forward: gltfWireRequired(parseGltfDiff),
  inverse: gltfWireRequired(parseGltfDiff),
  touchedPaths: gltfWireRequired(gltfWireArray(gltfWireString)),
  touchedRegions: gltfWireRequired(gltfWireArray(parseGltfTouchedRegion)),
});

/** 🔀️ Reads a leaf's phase wire through the leaf's own payload reader. */
export const gltfWireApplyPhase = <P>(apply: GltfWireReader<P>): GltfWireReader<GltfApplyPhase<P>> =>
  gltfWireObject<GltfApplyPhase<P>>({ phase: gltfWireRequired(gltfWireLiteral("apply")), value: gltfWireRequired(apply) });
//#endregion 📥️Parsers
