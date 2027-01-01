/** 🎨️ The mesh render components of the world: the auto-fit, the accepted-frame diagnostics, the projection content frame, the celebrating conic material and the paint textured mesh, with the r3f hooks the world hosts share.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | World3dHost}; the mesh style palette, the instance celebration store, the mesh parsing and residency, the mesh geometry and appearance and the GLB bounds and styling live in its child folders, and every importer names the owner of the item it uses.
 */
import { applyWorldMaterialOpacityV1 } from "./🌫️instance-opacity/🟦️.ts";

import * as React from "../../⚛️react-port/🟦️.ts";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useSyncExternalStore, type ComponentProps } from "../../⚛️react-port/🟦️.ts";
import { WorldBrandContext } from "./🖌️mesh-style-palette/🟦️.ts";

// #region 🔌️Adapters
import { sceneHostPort, Box3, BufferGeometry, DoubleSide, Group, Mesh, MeshStandardMaterial, OrthographicCamera, TextureLoader, Vector3 } from "@semio-tech/ui-react";
import { DEFAULT_LOD_GRID_FACTOR, DEFAULT_MANUAL_LOD, frameWorldProjectionPose, lodFromCameraDistance, lodGridStepWorld, lodOrbitDistanceForCamera, WORLD_REFERENCE_DEFAULT_WIDTH, worldProjectionModeFov, worldSceneContentBoundsKey, type WorldCameraState, type WorldProjectionSpec, type WorldSceneContentBounds } from "@semio-tech/framework/infinite/world/r3f";

// #endregion 🔌️Adapters
import { runtimeDiagnosticsEnabled } from "../../🏛️ShellHost/🔌️extension-runtime/🟦️.ts";
import { fitCameraFromBounds, world3dAutoFitRigKey, world3dBoundsRadius, type WorldInstanceRecord, type WorldLodRecord, type WorldMeshRecord, type WorldParsedCameraState, type WorldReferenceRecord } from "../🔭️scene-schema/🟦️.ts";
import { worldShotFitLensV1, type WorldShotExtentV1 } from "../🔲️shot-frame/🟦️.ts";
import { WORLD_AUTO_FIT_PATIENCE_MS, type WorldAutoFitMemoryV1, worldAutoFitAppliedV1, worldAutoFitBoundsV1, worldAutoFitAfterEmptyingV1, worldAutoFitDueV1, worldAutoFitWholeV1 } from "../⏳️fit-arrival/🟦️.ts";
import { type MeshStyleColors, type MeshStyleKind, type MeshStylePalette } from "./🖌️mesh-style-palette/🟦️.ts";
import { celebrateConicAngleRadians, createCelebratingConicMaterial } from "./🎊️instance-celebration/🟦️.ts";
import type { WorldMeshAppearance } from "./🔺️mesh-geometry-and-appearance/🟦️.ts";
import { worldFaceOrientationMaterialV1 } from "./🧭️face-orientation/🟦️.ts";
import { worldShadingMaterial, worldWireOverlayMaterial } from "./🌓️shading-materials/🟦️.ts";
import { type WorldViewOptions } from "../🌤️view-environment/🟦️.ts";
import { paintTextureUrl, WORLD_SOLID_MESH_USER_DATA } from "./🪟️glb-bounds-and-styling/🟦️.ts";
import { applyWorldSurfaceTint, WORLD_BLENDED_SHADOW_HOOKS, WORLD_SURFACE_DEPTH_OFFSET, worldGroupMaterials, worldShadowCastsV1, worldSurfaceCopy, worldSurfaceTintV1 } from "./🪟️surface-look/🟦️.ts";

export const { useFrame, useLoader, useThree } = sceneHostPort.fiber;

//#region 🔖️World3dHost
//#region WorldSceneParsing
//#region WorldMeshPaint
//#region 🎉️WorldInstanceCelebrate
/** 🎉️ Spinning primary/secondary/tertiary conic fill — the 3D counterpart of `[data-celebrated="true"]`'s CSS ring. */
function CelebratingConicMaterial({ opacity = 1 }: { readonly opacity?: number }) {
  const invalidate = useThree((state) => state.invalidate);
  const brand = React.useContext(WorldBrandContext);
  const material = useMemo(() => {
    const next = createCelebratingConicMaterial(opacity, brand);
    next.setValues(WORLD_SURFACE_DEPTH_OFFSET);
    return next;
  }, [brand, opacity]);
  useEffect(() => () => material.dispose(), [material]);
  useFrame(() => {
    const angleUniform=material.uniforms.uAngle;if(!angleUniform)throw Error("Owned rotating texture uniform required");
    angleUniform.value = celebrateConicAngleRadians();
    invalidate();
  });
  return <primitive object={material} attach="material" />;
}

//#endregion 🎉️WorldInstanceCelebrate
//#endregion WorldMeshPaint
/** 🎯️ Fits the orbit camera to the producer's published bounds (or, absent those, the delivered shapes, or the scene
 * group's own AABB) once per fit key when the whole document is here, preserving the view direction; see
 * {@link ../⏳️fit-arrival/🟦️.ts} for the framing of a part while the rest is still on the way. */
export function WorldAutoFit({
  groupRef,
  fitKey,
  memory,
  padding,
  camera,
  bounds,
  instances,
  meshes,
  userMoved,
  onFitted,
  sheet,
}: {
  readonly groupRef: React.RefObject<Group | null>;
  readonly fitKey: string;
  readonly memory: { current: WorldAutoFitMemoryV1 };
  readonly padding: number;
  readonly camera: WorldParsedCameraState;
  readonly bounds: readonly [readonly number[], readonly number[]] | null;
  readonly instances: readonly WorldInstanceRecord[];
  readonly meshes: readonly WorldMeshRecord[];
  readonly userMoved: boolean;
  readonly onFitted: (state: WorldCameraState) => void;
  /** 🔲️ The sheet of the shot frame over the view: the fit fills that frame, not the whole viewport. */
  readonly sheet?: WorldShotExtentV1;
}): null {
  const { camera: sceneCamera, controls, invalidate, size } = useThree();
  const targetScratch = useMemo(() => new Vector3(), []);
  useEffect(() => {
    const wake = setTimeout(invalidate, WORLD_AUTO_FIT_PATIENCE_MS + 100);
    return () => clearTimeout(wake);
  }, [fitKey, instances, meshes, invalidate]);
  const held = useRef(0);
  useEffect(() => {
    memory.current = worldAutoFitAfterEmptyingV1(memory.current, held.current, instances.length);
    held.current = instances.length;
  }, [instances, memory]);
  useFrame(() => {
    if (!sceneCamera) return;
    const group = groupRef.current;
    if (!group) return;
    const cameraFitKey = world3dAutoFitRigKey(fitKey, sceneCamera);
    const due = worldAutoFitDueV1(memory.current, cameraFitKey, userMoved, () => bounds !== null || worldAutoFitWholeV1(instances, meshes), performance.now());
    memory.current = due.memory;
    if (!due.phase) return;
    const extent = bounds ?? worldAutoFitBoundsV1(instances, meshes);
    let center: readonly [number, number, number];
    let radius: number;
    if (extent) {
      const [minimum, maximum] = extent;
      center = [((minimum[0] ?? 0) + (maximum[0] ?? 0)) * 0.5, ((minimum[1] ?? 0) + (maximum[1] ?? 0)) * 0.5, ((minimum[2] ?? 0) + (maximum[2] ?? 0)) * 0.5];
      radius = world3dBoundsRadius(minimum, maximum);
    } else {
      const box = new Box3().setFromObject(group);
      if (box.isEmpty()) return;
      const boxCenter = box.getCenter(new Vector3());
      const boxMinimum = box.min;
      const boxMaximum = box.max;
      center = [boxCenter.x, boxCenter.y, boxCenter.z];
      radius = world3dBoundsRadius([boxMinimum.x, boxMinimum.y, boxMinimum.z], [boxMaximum.x, boxMaximum.y, boxMaximum.z]);
    }
    if (radius <= 0) return;
    memory.current = worldAutoFitAppliedV1(memory.current, cameraFitKey, due.phase);
    const lens = sheet ? worldShotFitLensV1(camera.projection ?? "perspective", size, sheet) : null;
    const aspect = lens?.aspect ?? (sceneCamera as { aspect?: number }).aspect ?? 1;
    const framed = fitCameraFromBounds(center, radius, camera, padding, aspect, lens?.size ?? size);
    const fitted = { ...framed, zoom: lens?.zoom ?? framed.zoom };
    const orbit = controls as { target: Vector3; update?: () => void } | null;
    const target = orbit?.target ?? targetScratch;
    target.set(fitted.target[0], fitted.target[1], fitted.target[2]);
    sceneCamera.position.set(fitted.position[0], fitted.position[1], fitted.position[2]);
    if ("zoom" in sceneCamera) sceneCamera.zoom = fitted.zoom;
    sceneCamera.updateProjectionMatrix();
    if (orbit) orbit.update?.();
    else sceneCamera.lookAt(target);
    invalidate();
    onFitted({ ...camera, position: fitted.position, target: fitted.target, zoom: fitted.zoom });
  });
  return null;
}

type WorldAcceptedFrameDiagnosticsProps = {
  readonly surfaceId: string;
  readonly windowInstanceId?: string | null;
  readonly projection: WorldProjectionSpec;
  readonly cameraTarget: readonly [number, number, number];
  readonly contentBounds: WorldSceneContentBounds | null;
  readonly references: readonly WorldReferenceRecord[];
  readonly lod: WorldLodRecord;
};

/** 🩺️ Emits one deduplicated, diagnostics-gated receipt from the actual R3F camera after
 * projection/framing and LOD frame runners have accepted their inputs. */
export function WorldAcceptedFrameDiagnostics(props: WorldAcceptedFrameDiagnosticsProps): null {
  const { camera, controls, size } = useThree();
  const fallbackTarget = useMemo(() => new Vector3(), []);
  const lastReceiptRef = useRef("");
  useFrame(() => {
    if (!runtimeDiagnosticsEnabled()) return;
    const target = (controls as { readonly target?: Vector3 } | null)?.target ?? fallbackTarget.set(...props.cameraTarget);
    const orbitDistance = camera.position.distanceTo(target);
    const lodDistance = lodOrbitDistanceForCamera(camera, orbitDistance, size.height);
    const automaticLod = props.lod.automaticLod ?? true;
    const depthVariableLod = props.lod.depthVariableLod ?? false;
    const manualLod = props.lod.manualLod ?? DEFAULT_MANUAL_LOD;
    const sceneLod = automaticLod || depthVariableLod ? lodFromCameraDistance(lodDistance, 100) : manualLod;
    const gridFactor = props.lod.gridFactor ?? DEFAULT_LOD_GRID_FACTOR;
    const receipt = {
      surfaceId: props.surfaceId,
      windowInstanceId: props.windowInstanceId ?? null,
      projection: props.projection,
      camera: {
        kind: camera.type,
        position: camera.position.toArray(),
        target: target.toArray(),
        up: camera.up.toArray(),
        quaternion: camera.quaternion.toArray(),
        fov: "fov" in camera && typeof camera.fov === "number" ? camera.fov : null,
        zoom: "zoom" in camera && typeof camera.zoom === "number" ? camera.zoom : 1,
        near: "near" in camera && typeof camera.near === "number" ? camera.near : null,
        far: "far" in camera && typeof camera.far === "number" ? camera.far : null,
      },
      viewport: { width: size.width, height: size.height, aspect: size.height > 0 ? size.width / size.height : null },
      contentBounds: props.contentBounds,
      references: props.references.filter((reference) => !reference.hidden).map((reference) => ({ id: reference.id, origin: reference.origin, widthWorld: reference.widthWorld ?? WORLD_REFERENCE_DEFAULT_WIDTH })),
      grid: { automaticLod, depthVariableLod, distanceReference: 100, orbitDistance, lodDistance, sceneLod, gridFactor, gridStepWorld: lodGridStepWorld(sceneLod, gridFactor) },
    };
    const encoded = JSON.stringify(receipt);
    if (encoded === lastReceiptRef.current) return;
    lastReceiptRef.current = encoded;
    console.info(`[TRACE] react-world-frame ${encoded}`);
  });
  return null;
}

/** 📷️ Viewport-aware reframe for a projection seed so orthographic panes fit content — re-runs whenever
 * {@link worldSceneContentBoundsKey} changes (a running tool grows the scene) until the host stops enabling it
 * (user-owned orbit/pan/zoom). */
export function WorldProjectionContentFrame(props: {
  readonly enabled: boolean;
  readonly spec: WorldProjectionSpec | undefined;
  readonly bounds: WorldSceneContentBounds | null;
  readonly fov: number;
  readonly onFramed: (state: WorldParsedCameraState) => void;
}): null {
  const size = useThree((state) => state.size);
  const getThree = useThree((state) => state.get);
  const invalidate = useThree((state) => state.invalidate);
  const framedBoundsKeyRef = useRef<string | null>(null);
  const onFramedRef = useRef(props.onFramed);
  onFramedRef.current = props.onFramed;
  const boundsKey = worldSceneContentBoundsKey(props.bounds);
  useLayoutEffect(() => {
    if (!props.enabled || !props.spec || !props.bounds || !boundsKey) return;
    if (size.width < 1 || size.height < 1) return;
    if (framedBoundsKeyRef.current === boundsKey) return;
    framedBoundsKeyRef.current = boundsKey;
    const { camera, controls: rawControls } = getThree();
    const controls = rawControls as { target: Vector3; update?: () => void } | null;
    const pose = frameWorldProjectionPose(props.spec, props.bounds, { viewportWidth: size.width, viewportHeight: size.height });
    const framed: WorldParsedCameraState = { ...pose, fov: worldProjectionModeFov(props.spec) ?? props.fov, explicitProjection: true, projectionFrame: "content" };
    const ortho = camera as OrthographicCamera & { readonly isOrthographicCamera?: boolean };
    if (ortho.isOrthographicCamera) {
      ortho.left = size.width / -2;
      ortho.right = size.width / 2;
      ortho.top = size.height / 2;
      ortho.bottom = size.height / -2;
      ortho.zoom = framed.zoom;
      ortho.position.set(framed.position[0], framed.position[1], framed.position[2]);
      ortho.up.set(framed.up?.[0] ?? 0, framed.up?.[1] ?? 1, framed.up?.[2] ?? 0);
      const target = controls?.target;
      if (target) {
        target.set(framed.target[0], framed.target[1], framed.target[2]);
        controls?.update?.();
      } else {
        ortho.lookAt(framed.target[0], framed.target[1], framed.target[2]);
      }
      ortho.updateProjectionMatrix();
    } else if (camera) {
      camera.position.set(framed.position[0], framed.position[1], framed.position[2]);
      camera.up.set(framed.up?.[0] ?? 0, framed.up?.[1] ?? 1, framed.up?.[2] ?? 0);
      const target = controls?.target;
      if (target) {
        target.set(framed.target[0], framed.target[1], framed.target[2]);
        controls?.update?.();
      } else {
        camera.lookAt(framed.target[0], framed.target[1], framed.target[2]);
      }
      if ("zoom" in camera) (camera as OrthographicCamera).zoom = framed.zoom;
      if ("updateProjectionMatrix" in camera) (camera as OrthographicCamera).updateProjectionMatrix();
    }
    invalidate();
    onFramedRef.current(framed);
  }, [boundsKey, getThree, invalidate, props.bounds, props.enabled, props.fov, props.spec, size.height, size.width]);
  return null;
}

/** 🖍️ How strongly a view-shaded surface is tinted while selected, highlighted or hovered; its own material stays visible. */
const WORLD_SELECTION_TINTS: Partial<Record<MeshStyleKind, number>> = { selected: 0.32, highlighted: 0.24, hovered: 0.14 };

/** 🖼️ The shaded mesh of one element: authored, textured or vertex colours as its material, hover and selection tinted over it, translucent triangles blended and both shadow flags set. */
export function PaintTexturedMesh({
  geometry,
  style,
  styleKind,
  palette,
  textureBase64,
  appearance,
  flatShading,
  seeThrough,
  orientation,
  viewShading,
  onSurfaceMesh,
  children,
  ...meshProps
}: {
  readonly geometry: BufferGeometry;
  readonly style: MeshStyleColors;
  readonly styleKind: MeshStyleKind;
  readonly palette: MeshStylePalette;
  readonly textureBase64?: string;
  readonly appearance?: WorldMeshAppearance | null;
  readonly flatShading?: boolean;
  readonly seeThrough?: boolean;
  readonly orientation?: boolean;
  /** 🌗️ The environment's shading; absent or `material` paints what the record says. */
  readonly viewShading?: WorldViewOptions["shading"];
  readonly children?: React.ReactNode;
  readonly onSurfaceMesh?: (mesh: Mesh | null) => void;
} & ComponentProps<"mesh">) {
  const flat = flatShading || geometry.userData.world3dFlat === true;
  const orientationMaterial = useMemo(() => (orientation ? applyWorldMaterialOpacityV1(worldFaceOrientationMaterialV1(), style.opacity) : null), [orientation, style.opacity]);
  useEffect(() => () => orientationMaterial?.dispose(), [orientationMaterial]);
  const paintMap = textureBase64 ? useLoader(TextureLoader, paintTextureUrl(textureBase64)) : null;
  const invalidate=useThree(state=>state.invalidate);
  const renderer=useThree(state=>state.gl);
  const appearanceState=useSyncExternalStore(useCallback(listener=>{appearance?.listeners.add(listener);return ()=>appearance?.listeners.delete(listener);},[appearance]),()=>`${appearance?.pending ?? 0}:${appearance?.fault ?? ""}:${appearance?.closed ?? false}`,()=>"0::false");
  useEffect(()=>{if(!appearance)return;const listener=()=>invalidate();appearance.listeners.add(listener);return ()=>{appearance.listeners.delete(listener);};},[appearance,invalidate]);
  const provisional = styleKind === "provisional";
  const celebrating = styleKind === "celebrated";
  const authored = Boolean(appearance && !appearance.closed && appearance.materials.length > 0) && !provisional && !celebrating;
  const replaced = provisional || celebrating;
  const override = !replaced && viewShading && viewShading !== "material" && viewShading !== "overlay" ? worldShadingMaterial(renderer, viewShading, flat) : null;
  const overrideMaterial = useMemo(() => override && style.opacity < 1 ? applyWorldMaterialOpacityV1(override.clone(), style.opacity) : override, [override, style.opacity]);
  useEffect(() => () => { if (overrideMaterial && overrideMaterial !== override) overrideMaterial.dispose(); }, [overrideMaterial, override]);
  const overlayTint = override && !orientationMaterial ? WORLD_SELECTION_TINTS[styleKind] : undefined;
  const bindMorphs = useCallback((mesh: Mesh | null) => {
    if (mesh?.geometry.morphAttributes.position && mesh.morphTargetInfluences?.length !== mesh.geometry.morphAttributes.position.length) mesh.updateMorphTargets();
  }, []);
  const bindSurface = useCallback((mesh: Mesh | null) => { bindMorphs(mesh); onSurfaceMesh?.(mesh); }, [bindMorphs, onSurfaceMesh]);
  const heatmap = geometry.userData.world3dHeatmap === true;
  const vertexColors = geometry.hasAttribute("color") && !provisional;
  const tint = worldSurfaceTintV1(styleKind, palette, heatmap, authored);
  const tinted = tint[3] > 0;
  const color = vertexColors ? "#ffffff" : provisional || styleKind === "disabled" ? style.meshColor : palette.neutral.meshColor;
  const emissive = provisional ? style.meshColor : "#000000";
  const surface = useMemo(() => {
    if (orientation || celebrating || override) return null;
    if (authored) {
      if (!tinted && style.opacity === 1) return { material: appearance!.materials, owned: [] };
      const copies = appearance!.materials.map((source) => applyWorldMaterialOpacityV1(applyWorldSurfaceTint(worldSurfaceCopy(source as MeshStandardMaterial), "uniform"), style.opacity));
      return { material: copies, owned: copies };
    }
    const base = applyWorldSurfaceTint(new MeshStandardMaterial({ ...WORLD_SURFACE_DEPTH_OFFSET, color, vertexColors, map: paintMap, side: DoubleSide, flatShading: flat === true, metalness: 0, roughness: 1, emissive, emissiveIntensity: provisional ? style.emissiveIntensity : 0, transparent: style.opacity < 1, opacity: style.opacity, depthWrite: !seeThrough }), "uniform");
    const material = vertexColors ? worldGroupMaterials(geometry, base) : base;
    return { material, owned: [material].flat() };
  }, [appearance, appearanceState, authored, override, celebrating, color, emissive, flat, geometry, orientation, paintMap, provisional, seeThrough, style.emissiveIntensity, style.opacity, tinted, vertexColors]);
  useEffect(() => () => surface?.owned.forEach((material) => material.dispose()), [surface]);
  useLayoutEffect(() => {
    for (const material of surface?.owned ?? []) {
      const uniform = material.userData.world3dTint as { value: number[] } | undefined;
      uniform?.value.splice(0, 4, ...tint);
    }
    invalidate();
  });
  return (
    <mesh geometry={geometry} userData={WORLD_SOLID_MESH_USER_DATA} castShadow={!seeThrough && worldShadowCastsV1(geometry)} receiveShadow {...(geometry.userData.world3dBlended === true ? WORLD_BLENDED_SHADOW_HOOKS : {})} {...meshProps} ref={bindSurface}>
      {orientationMaterial ? <primitive object={orientationMaterial} attach="material" dispose={null} /> : overrideMaterial ? <primitive object={overrideMaterial} attach="material" dispose={null} /> : surface ? <primitive object={surface.material} attach="material" dispose={null} /> : <CelebratingConicMaterial opacity={style.opacity} />}
      {overlayTint !== undefined ? (
        <mesh ref={bindMorphs} geometry={geometry} raycast={() => null} renderOrder={1}>
          <meshBasicMaterial color={style.lineColor} transparent opacity={overlayTint} side={DoubleSide} depthWrite={false} polygonOffset polygonOffsetFactor={-1} />
        </mesh>
      ) : null}
      {viewShading === "overlay" && !replaced ? (
        <mesh ref={bindMorphs} geometry={geometry} raycast={() => null} renderOrder={2}>
          <primitive object={worldWireOverlayMaterial(renderer)} attach="material" dispose={null} />
        </mesh>
      ) : null}
      {children}
    </mesh>
  );
}
//#endregion WorldSceneParsing
//#endregion 🔖️World3dHost
