/** 🧊️ World3d instance layers, instance node: the per-instance node that paints a mesh or primitive with its pose, paint ids and highlight, and the cached orientation quaternion of an instance. */
import { applyWorldMaterialOpacityV1, worldInstanceOpacityV1 } from "../../🎨️mesh-render/🌫️instance-opacity/🟦️.ts";
import { useCallback, useEffect, useMemo } from "../../../⚛️react-port/🟦️.ts";
import { reactHostPort, sceneHostPort, BufferGeometry, DoubleSide, EdgesGeometry, Group, Line, Quaternion, type Object3D } from "@semio-tech/ui-react";
import { ToolRunProvisionalOutline } from "../../⏯️tool-run-trace/🟦️.tsx";
import { useToolRunProvisional } from "../../../⏯️tool-run-trace/🟦️.tsx";
import { world3dGlbHitFaceId, type World3dSubElementPaint } from "../../📏️modelling/🟦️.tsx";
import { runtimeDiagnosticsEnabled } from "../../../🏛️ShellHost/🔌️extension-runtime/🟦️.ts";
import { worldShadingOpacityV1, type WorldEnvironmentMaterialRecord, type WorldHoverComponent, type WorldInstanceRecord, type WorldMeshData, type WorldMeshRecord, type WorldSelectionTargets } from "../../🔭️scene-schema/🟦️.ts";
import { PaintTexturedMesh } from "../../🎨️mesh-render/🟦️.tsx";
import { worldSurfaceRaycast } from "../../🎨️mesh-render/🌲️surface-raycast/🟦️.ts";
import { useWorldPickGateV1 } from "../../🛑️pick-gate/🟦️.tsx";
import { createWorldStaticSurfacePickerV1 } from "./👷️surface-pick-binding.ts";
import { type WorldViewOptions } from "../../🌤️view-environment/🟦️.ts";
import { bindWorldInstanceRootMatrix } from "../🔢️instance-matrix/🟦️.ts";
import { type MeshStylePalette, resolveMeshSelectionPreviewStyle, semanticColorsFromPalette, worldInstanceHighlighted, worldMeshMaterialRevision } from "../../🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts";
import { useCelebratingWorldInstanceIds } from "../../🎨️mesh-render/🎊️instance-celebration/🟦️.ts";
import { buildEdgeOverlayGeometry, buildFaceOverlayGeometry, buildVertexOverlayGeometry, faceExtentFromMesh, isCurveOnlyWorldMesh, type VertexPickData, type WorldMeshAppearance } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { WORLD_VERTEX_DOT_PX } from "../../🎨️mesh-render/🪟️glb-bounds-and-styling/🟦️.ts";
import { WorldMeshAsset } from "../../⏳️mesh-loading/🟦️.tsx";
import { GlbInstanceMesh, GlbSubElementLayer, resetWorldGlbCache, retainWorldGlbSource, worldGlbSourceCanCancel, openWorldGlbSource } from "../../🧩️glb-surface/🟦️.tsx";
import { WORLD_SURFACE_DEPTH_OFFSET } from "../../🎨️mesh-render/🪟️surface-look/🟦️.ts";
import { world3dComponentOccluded, world3dLinePick, worldInstanceMeshRaycast, worldInstanceSurfaceAnswers, world3dPressIsForPartV1 } from "../../🔗️instance-selection/🟦️.ts";
import { type WorldPaintOrigin } from "../../🧮️gumball-math/🟦️.ts";
import { type WorldBrushOutlineHandle } from "../🖌️brush-outline/🟦️.tsx";
import { needsWorldGlbDrawV1, recordWorldDraw } from "../🧾️draw-receipts/🟦️.ts";
import { useWorldInstanceChrome } from "../🪟️instance-chrome-store/🟦️.ts";

//#region 🔖️World3dHost
//#region WorldSceneParsing
/** 🖱️ Whether the face under the pointer takes the event: a brush takes every face, a pick the whole shape or a face that has an id; any other face lets the event pass to what lies behind it. */
export function world3dFaceHandles(targets: WorldSelectionTargets, painting: boolean, faceIndex: number | null | undefined, faceIds: ArrayLike<number> | undefined): boolean {
  return painting || targets.mesh === true || (targets.face === true && faceIndex != null && faceIds?.[faceIndex] != null);
}

/** 📏️ The two ends of every segment of a line-segment position buffer, as wide lines take them. */
export function world3dSegmentPoints(positions: ArrayLike<number>): [number, number, number][] {
  return Array.from({ length: Math.floor(positions.length / 6) * 2 }, (_, point) => [positions[point * 3]!, positions[point * 3 + 1]!, positions[point * 3 + 2]!]);
}

/** 🖍️ Marked edges at their width in screen pixels, over every surface; the graphics line of `lineSegments` is one pixel whatever it is asked. */
function WorldWideEdges({ geometry, color, width, renderOrder }: { readonly geometry: BufferGeometry; readonly color: string; readonly width: number; readonly renderOrder: number }) {
  const points = useMemo(() => world3dSegmentPoints(geometry.getAttribute("position").array), [geometry]);
  return <Line segments points={points} color={color} lineWidth={width} depthTest={false} renderOrder={renderOrder} raycast={() => null} userData={{ worldComponentLineSource: geometry }} />;
}

export const WorldInstanceNode = reactHostPort.memo(function WorldInstanceNode({
  instance,
  sceneRevision,
  committedRevision,
  visualCurrent,
  index,
  meshRecord,
  meshData,
  geometry,
  appearance,
  borderGeometry,
  palette,
  vertexPick,
  edgeGeometry,
  paintTextureBase64,
  position,
  scale,
  quaternion,
  targets: sceneTargets,
  activeObjectId,
  selectionMode,
  selectedComponentIds,
  previewComponentIds,
  hoveredComponent,
  showEdges,
  shading,
  viewShading,
  pickEnabled,
  onPaintAt,
  paintFromHit,
  onPaintHover,
  flatShading,
  onInstancePointerDown,
  onInstancePointerMove,
  onWorldPick,
  onComponentHover,
  mergeMode,
  previewInstanceSelected,
  environmentMaterial,
  environmentShadowEnabled,
  faceDragActive,
  onFaceDragStart,
  subElementPaint,
  onRootRef,
}: {
  readonly instance: WorldInstanceRecord;
  readonly sceneRevision?: number;
  readonly committedRevision?: string;
  readonly visualCurrent?: boolean;
  readonly index: number;
  readonly meshRecord?: WorldMeshRecord;
  readonly meshData?: WorldMeshData;
  readonly geometry?: BufferGeometry;
  readonly appearance?: WorldMeshAppearance | null;
  /** 🎨️ Shared per-meshId edge outline geometry (see {@link WorldInstancesLayer}'s `geometries` memo); never rebuilt per instance. */
  readonly borderGeometry?: EdgesGeometry;
  readonly palette: MeshStylePalette;
  readonly vertexPick: VertexPickData | null;
  readonly edgeGeometry: BufferGeometry | null;
  readonly paintTextureBase64?: string;
  readonly position: readonly [number, number, number];
  readonly scale: readonly [number, number, number];
  readonly quaternion?: Quaternion;
  readonly targets: WorldSelectionTargets;
  readonly activeObjectId?: string;
  readonly selectionMode: string;
  readonly selectedComponentIds: ReadonlySet<number>;
  readonly previewComponentIds: ReadonlySet<number>;
  readonly hoveredComponent?: WorldHoverComponent;
  readonly showEdges?: boolean;
  readonly shading?: string;
  /** 🌗️ The environment's shading; the selection lane's `shading` word wins over it. */
  readonly viewShading?: WorldViewOptions["shading"];
  readonly pickEnabled: boolean;
  readonly onPaintAt?: (objectId: string, u: number, v: number, origin: WorldPaintOrigin) => void;
  readonly onPaintHover: WorldBrushOutlineHandle["show"];
  readonly paintFromHit: (objectId: string, mesh: WorldMeshData, event: { faceIndex?: number | null; uv?: { x: number; y: number } }, origin: WorldPaintOrigin) => void;
  readonly flatShading?: boolean;
  readonly onInstancePointerDown: (id: string, index: number, event: { shiftKey: boolean; ctrlKey: boolean; metaKey: boolean }) => void;
  readonly onInstancePointerMove: (id: string | null) => void;
  readonly onWorldPick: (args: { granularity: string; id: number; merge: string; objectId?: string }) => void;
  readonly onComponentHover: (args: { objectId: string; mode: string; id: number } | null) => void;
  readonly mergeMode: (event: { shiftKey?: boolean; ctrlKey?: boolean; metaKey?: boolean }) => string;
  /** 🖱️➡️ When true, pointer-down on an already-selected face starts a push/pull drag instead of falling through to selection/orbit. */
  readonly faceDragActive?: boolean;
  readonly onFaceDragStart?: (args: { objectId: string; faceId: number; normal: readonly [number, number, number]; point: readonly [number, number, number]; faceExtent?: readonly [number, number] }) => void;
  /** 👻️ Live marquee-drag merged selection state for this instance; undefined when no drag is in progress. */
  readonly previewInstanceSelected?: boolean;
  readonly environmentMaterial?: WorldEnvironmentMaterialRecord;
  readonly environmentShadowEnabled?: boolean;
  /** 🖍️ Sub-element hover and selection paint: theme defaults unless the scene's highlight tokens override a granularity. */
  readonly subElementPaint: World3dSubElementPaint;
  /** ⚡️ Registers the instance root group for imperative mid-drag gumball live preview. */
  readonly onRootRef?: (id: string, group: Group | null) => void;
}) {
  const makeReportDraw = (source?: string): Object3D["onAfterRender"] => {
    let reportedCanvas: HTMLCanvasElement | null = null;
    return (renderer, _scene, _camera, drawnGeometry) => {
      const canvas = renderer.domElement;
      const revision = String(sceneRevision ?? "");
      const surface = canvas.closest<HTMLElement>("[data-meshes-json]");
      const vertices = drawnGeometry.getAttribute("position")?.count ?? 0;
      if (!visualCurrent || !revision || surface?.dataset.worldGeometryRevision !== revision || vertices <= 0 || (reportedCanvas === canvas && canvas.dataset.worldGeometryRevision === revision && !needsWorldGlbDrawV1(canvas, surface, revision, instance.id))) return;
      reportedCanvas = canvas;
      recordWorldDraw(canvas, surface, revision, visualCurrent, instance.interactionId ?? instance.id, instance.id, instance.meshId ?? instance.id, vertices, source, source ? committedRevision : undefined);

      if (runtimeDiagnosticsEnabled()) {}
    };
  };
  const reportDraw = useMemo(() => makeReportDraw(), [instance.id, instance.interactionId, instance.meshId, sceneRevision, visualCurrent]);
  const reportGlbDraw = useMemo(() => makeReportDraw(meshRecord?.url), [instance.id, instance.interactionId, instance.meshId, sceneRevision, visualCurrent, meshRecord?.url, committedRevision]);
  const rootRef = useCallback(
    (group: Group | null) => {
      if (group) bindWorldInstanceRootMatrix(group, instance.matrix);
      onRootRef?.(instance.id, group);
    },
    [instance.id, instance.matrix, onRootRef],
  );
  const rootUserData = useMemo(() => ({ ...WORLD_INSTANCE_ROOT_USER_DATA, world3dInstanceId: instance.id }), [instance.id]);
  const chrome = useWorldInstanceChrome(instance.id, instance.objectKind);
  const componentPickable = instance.componentPickable !== false;
  const isActiveObject = componentPickable && (instance.id === activeObjectId || (instance.interactionId != null && instance.interactionId === activeObjectId));
  const colors = semanticColorsFromPalette(palette);
  const celebratingIds = useCelebratingWorldInstanceIds();
  const provisional = useToolRunProvisional(instance) || instance.provisional === true;
  const styleKind = resolveMeshSelectionPreviewStyle(
    { ...instance, provisional, selected: chrome.selected, hovered: chrome.hovered, highlighted: worldInstanceHighlighted(chrome.highlighted, instance), celebrating: celebratingIds.has(instance.id) },
    chrome.previewSelected ?? previewInstanceSelected,
  );
  const shadingFactor = worldShadingOpacityV1(shading);
  const opacityFactor = shadingFactor * worldInstanceOpacityV1(instance.opacity);
  const paint = instance.tint && styleKind === "neutral" ? { ...palette.neutral, meshColor: instance.tint } : palette[styleKind];
  const style = opacityFactor === 1 ? paint : { ...paint, opacity: paint.opacity * opacityFactor };
  const glbUsesEnvironmentColor = styleKind === "neutral" && environmentMaterial?.color != null;
  const glbColor = glbUsesEnvironmentColor ? environmentMaterial!.color! : style.meshColor;
  const glbEmissive = glbUsesEnvironmentColor && environmentMaterial?.emissive ? environmentMaterial.emissive : style.meshColor;
  const glbEmissiveIntensity = glbUsesEnvironmentColor && environmentMaterial?.emissive ? (environmentMaterial.emissiveIntensity ?? 1) : style.emissiveIntensity;
  const targets = componentPickable ? sceneTargets : { ...sceneTargets, vertex: false, edge: false, face: false };
  const meshReachable = !targets.exclusive || targets.mesh === true;
  const instancePickEnabled = pickEnabled && !instance.disabled && !provisional && (componentPickable || meshReachable);
  const wholePickEnabled = instancePickEnabled && meshReachable;
  const surfaceAnswers = worldInstanceSurfaceAnswers({ picked: instancePickEnabled, painted: onPaintAt !== undefined, disabled: instance.disabled === true, provisional: Boolean(provisional) });
  const pickGate = useWorldPickGateV1();
  const prepareSurface = surfaceAnswers && visualCurrent !== false;
  const surfacePicker = useMemo(
    () => pickGate && prepareSurface ? createWorldStaticSurfacePickerV1(pickGate, geometry) : null,
    [pickGate, geometry, prepareSurface],
  );
  const surfaceYieldsToComponents = (targets.vertex || targets.edge) && !targets.face && !targets.mesh;
  const lockedClickClears = instance.disabled === true;
  const hoveredFaceId = componentPickable && hoveredComponent?.mode === "face" && hoveredComponent.objectId === instance.id ? hoveredComponent.id : undefined;
  const hoveredVertexId = componentPickable && hoveredComponent?.mode === "vertex" && hoveredComponent.objectId === instance.id ? hoveredComponent.id : undefined;
  const hoveredEdgeId = componentPickable && hoveredComponent?.mode === "edge" && hoveredComponent.objectId === instance.id ? hoveredComponent.id : undefined;
  const selectedFaceIds = componentPickable && selectionMode === "face" ? selectedComponentIds : WORLD_NO_COMPONENT_IDS;
  const selectedVertexIds = componentPickable && selectionMode === "vertex" ? selectedComponentIds : WORLD_NO_COMPONENT_IDS;
  const selectedEdgeIds = componentPickable && selectionMode === "edge" ? selectedComponentIds : WORLD_NO_COMPONENT_IDS;
  const previewFaceIds = selectionMode === "face" ? previewComponentIds : WORLD_NO_COMPONENT_IDS;
  const previewVertexIds = selectionMode === "vertex" ? previewComponentIds : WORLD_NO_COMPONENT_IDS;
  const previewEdgeIds = selectionMode === "edge" ? previewComponentIds : WORLD_NO_COMPONENT_IDS;
  const facePreviewOverlay = meshData && previewFaceIds.size > 0 ? buildFaceOverlayGeometry(meshData, previewFaceIds) : null;
  const edgePreviewOverlay = meshData && previewEdgeIds.size > 0 ? buildEdgeOverlayGeometry(meshData, previewEdgeIds) : null;
  const vertexPreviewOverlay = meshData && previewVertexIds.size > 0 ? buildVertexOverlayGeometry(meshData, previewVertexIds) : null;
  const faceSelectedOverlay = meshData ? buildFaceOverlayGeometry(meshData, selectedFaceIds) : null;
  const faceHoveredOverlay = meshData && hoveredFaceId != null ? buildFaceOverlayGeometry(meshData, new Set([hoveredFaceId])) : null;
  const edgeSelectedOverlay = meshData ? buildEdgeOverlayGeometry(meshData, selectedEdgeIds) : null;
  const edgeHoveredOverlay = meshData && hoveredEdgeId != null ? buildEdgeOverlayGeometry(meshData, new Set([hoveredEdgeId])) : null;
  const vertexSelectedOverlay = meshData ? buildVertexOverlayGeometry(meshData, selectedVertexIds) : null;
  const vertexHoveredOverlay = meshData && hoveredVertexId != null ? buildVertexOverlayGeometry(meshData, new Set([hoveredVertexId])) : null;

  const hasShadedMesh = Boolean(meshData && geometry && meshData.indices.length > 0);
  const isCurveOnly = Boolean(meshData && isCurveOnlyWorldMesh(meshData));
  const isPointOnly = Boolean(meshData && geometry && !meshData.mode && !hasShadedMesh && !edgeGeometry && meshData.positions.length > 0);
  const pointGeometry = targets.vertex && vertexPick ? vertexPick.geometry : isPointOnly ? geometry : undefined;
  const curveLineWidth = styleKind === "neutral" ? 2 : 4;
  const strokeMode = meshData?.mode === "lines" || meshData?.mode === "points" ? meshData.mode : null;
  const strokeSource = strokeMode ? appearance?.materials[0] : undefined;
  const strokeMaterial = useMemo(() => strokeSource && style.opacity < 1 ? applyWorldMaterialOpacityV1(strokeSource.clone(), style.opacity) : strokeSource, [strokeSource, style.opacity]);
  useEffect(() => () => { if (strokeMaterial && strokeMaterial !== strokeSource) strokeMaterial.dispose(); }, [strokeMaterial, strokeSource]);
  const strokeHandlers = strokeMode
    ? {
        onClick: (event: { shiftKey: boolean; ctrlKey: boolean; metaKey: boolean; stopPropagation: () => void }) => {
          if (!instancePickEnabled && !lockedClickClears) return;
          event.stopPropagation();
          onInstancePointerDown(instance.id, index, event);
        },
        onPointerMove: (event: { stopPropagation: () => void }) => {
          if (!instancePickEnabled) return;
          event.stopPropagation();
          onInstancePointerMove(instance.id);
        },
        onPointerOut: () => onInstancePointerMove(null),
      }
    : {};
  const strokeColor = styleKind === "neutral" ? undefined : style.lineColor;
  const haloGeometry = styleKind === "selected" ? edgeGeometry ?? borderGeometry : undefined;

  return (
    <group ref={rootRef} name={instance.id} position={position as [number, number, number]} scale={scale as [number, number, number]} quaternion={quaternion} userData={rootUserData}>
      {meshData ? (
        <>
          {strokeMode === "lines" && geometry ? (
            <lineSegments geometry={geometry} material={strokeColor ? undefined : strokeMaterial} raycast={worldInstanceMeshRaycast(instancePickEnabled, sceneHostPort.three.LineSegments.prototype.raycast)} onAfterRender={reportDraw} {...strokeHandlers}>
              {strokeColor || !strokeMaterial ? <lineBasicMaterial color={style.lineColor} transparent={style.opacity < 1} opacity={style.opacity} depthWrite={style.opacity >= 1} /> : null}
            </lineSegments>
          ) : null}
          {strokeMode === "points" && geometry ? (
            <points geometry={geometry} material={strokeColor ? undefined : strokeMaterial} raycast={worldInstanceMeshRaycast(instancePickEnabled, sceneHostPort.three.Points.prototype.raycast)} onAfterRender={reportDraw} {...strokeHandlers}>
              {strokeColor || !strokeMaterial ? <pointsMaterial color={style.lineColor} size={4} sizeAttenuation={false} transparent={style.opacity < 1} opacity={style.opacity} depthWrite={style.opacity >= 1} /> : null}
            </points>
          ) : null}
          {hasShadedMesh && !strokeMode && geometry ? (
            <PaintTexturedMesh
            onAfterRender={reportDraw}
            geometry={geometry}
            appearance={appearance}
            style={style}
            palette={palette}
            seeThrough={opacityFactor < 1}
            orientation={shading === "orientation"}
            styleKind={styleKind}
            viewShading={shading ? undefined : viewShading}
            name={`world3d-surface:${instance.id}`}
            textureBase64={paintTextureBase64}
            flatShading={flatShading}
            onSurfaceMesh={surfacePicker?.onSurfaceMesh}
            raycast={worldInstanceMeshRaycast(surfaceAnswers, surfacePicker?.raycast ?? worldSurfaceRaycast)}
            onPointerDown={(event) => {
              if (onPaintAt) {
                event.stopPropagation();
                if (event.button === 0) paintFromHit(instance.id, meshData, event, "press");
                return;
              }
              if (!world3dPressIsForPartV1(event) || !faceDragActive || !onFaceDragStart || !event.face) return;
              if (!(targets.face && event.faceIndex != null && meshData.faceIds?.[event.faceIndex] != null)) return;
              const faceId = meshData.faceIds[event.faceIndex]!;
              if (!(isActiveObject && selectionMode === "face" && selectedComponentIds.has(faceId))) return;
              event.stopPropagation();
              const normal = event.face.normal.clone().transformDirection(event.object.matrixWorld).normalize();
              onFaceDragStart({
                objectId: instance.id,
                faceId,
                normal: [normal.x, normal.y, normal.z],
                point: [event.point.x, event.point.y, event.point.z],
                faceExtent: faceExtentFromMesh(meshData, faceId),
              });
            }}
            onClick={(event) => {
              if (!onPaintAt && lockedClickClears) {
                event.stopPropagation();
                onInstancePointerDown(instance.id, index, event);
                return;
              }
              if (!onPaintAt && !instancePickEnabled) return;
              if (!world3dFaceHandles(targets, onPaintAt !== undefined, event.faceIndex, meshData.faceIds)) return;
              event.stopPropagation();
              if (onPaintAt) {
                paintFromHit(instance.id, meshData, event, "click");
              } else if (targets.face && event.faceIndex != null && meshData.faceIds?.[event.faceIndex] != null) {
                onWorldPick({
                  granularity: "face",
                  id: meshData.faceIds[event.faceIndex]!,
                  merge: mergeMode(event),
                  objectId: instance.id,
                });
              } else if (targets.mesh) {
                onInstancePointerDown(instance.id, index, event);
              }
            }}
            onPointerMove={(event) => {
              if (onPaintAt) {
                event.stopPropagation();
                if (geometry) onPaintHover({ point: event.point, face: event.face, object: event.object, geometry });
                if ((event.buttons & 1) !== 0) paintFromHit(instance.id, meshData, event, "drag");
                return;
              }
              if (!instancePickEnabled || surfaceYieldsToComponents) return;
              if (!world3dFaceHandles({ ...targets, mesh: meshReachable }, false, event.faceIndex, meshData.faceIds)) {
                if (hoveredFaceId !== undefined) onComponentHover(null);
                return;
              }
              event.stopPropagation();
              if (targets.face && event.faceIndex != null && meshData.faceIds?.[event.faceIndex] != null) {
                onComponentHover({
                  objectId: instance.id,
                  mode: "face",
                  id: meshData.faceIds[event.faceIndex]!,
                });
              } else if (meshReachable) {
                onInstancePointerMove(instance.id);
              }
            }}
            onPointerOut={() => {
              if (onPaintAt) onPaintHover(null);
              onInstancePointerMove(null);
              onComponentHover(null);
            }}
          ></PaintTexturedMesh>
          ) : null}
          {hasShadedMesh && borderGeometry && (showEdges ?? true) && !edgeGeometry && !provisional ? (
            <lineSegments geometry={borderGeometry} raycast={() => null} renderOrder={2}>
              <lineBasicMaterial color={style.lineColor} transparent={style.opacity < 1} opacity={style.opacity} depthWrite={style.opacity >= 1} />
            </lineSegments>
          ) : null}
          {provisional && borderGeometry ? <ToolRunProvisionalOutline color={palette.provisional.lineColor} geometry={borderGeometry} /> : null}
          {(targets.edge || isCurveOnly || (showEdges ?? true) || (selectionMode === "mesh" && selectedComponentIds.size > 0)) && edgeGeometry ? (
            <lineSegments
              onAfterRender={reportDraw}
              geometry={edgeGeometry}
              raycast={worldInstanceMeshRaycast(componentPickable || meshReachable, sceneHostPort.three.LineSegments.prototype.raycast)}
              renderOrder={2}
              onClick={(event) => {
                if (lockedClickClears) {
                  event.stopPropagation();
                  onInstancePointerDown(instance.id, index, event);
                  return;
                }
                if (!instancePickEnabled || (shadingFactor === 1 && world3dComponentOccluded(event.intersections, event.distance))) return;
                const hit = world3dLinePick(meshData?.edgeIds, event.index, targets.edge === true, isCurveOnly && meshReachable);
                if (!hit) return;
                event.stopPropagation();
                if (hit.mode === "edge") {
                  onWorldPick({ granularity: "edge", id: hit.id, merge: mergeMode(event), objectId: instance.id });
                } else {
                  onInstancePointerDown(instance.id, index, event);
                }
              }}
              onPointerMove={(event) => {
                if (!instancePickEnabled || (shadingFactor === 1 && world3dComponentOccluded(event.intersections, event.distance))) return;
                const hit = world3dLinePick(meshData?.edgeIds, event.index, targets.edge === true, isCurveOnly && meshReachable);
                if (!hit) return;
                event.stopPropagation();
                if (hit.mode === "edge") {
                  onComponentHover({ objectId: instance.id, mode: "edge", id: hit.id });
                } else {
                  onInstancePointerMove(instance.id);
                }
              }}
              onPointerOut={() => {
                if (isCurveOnly) onInstancePointerMove(null);
                if (targets.edge) onComponentHover(null);
              }}
            >
              <lineBasicMaterial color={style.lineColor} linewidth={isCurveOnly ? curveLineWidth : 1} />
            </lineSegments>
          ) : null}
          {haloGeometry ? (
            <lineSegments geometry={haloGeometry} raycast={() => null} renderOrder={3} userData={WORLD_SELECTION_HALO_USER_DATA}>
              <lineBasicMaterial color={palette.selected.lineColor} depthTest={false} />
            </lineSegments>
          ) : null}
          {pointGeometry ? (
            <points
              onAfterRender={reportDraw}
              geometry={pointGeometry}
              raycast={worldInstanceMeshRaycast(componentPickable || meshReachable, sceneHostPort.three.Points.prototype.raycast)}
              onClick={(event) => {
                if (lockedClickClears) {
                  event.stopPropagation();
                  onInstancePointerDown(instance.id, index, event);
                  return;
                }
                if (!instancePickEnabled || (shadingFactor === 1 && world3dComponentOccluded(event.intersections, event.distance))) return;
                event.stopPropagation();
                const vertexId = targets.vertex && event.index !== undefined ? vertexPick?.vertexIds[event.index] : undefined;
                if (vertexId !== undefined) {
                  onWorldPick({ granularity: "vertex", id: vertexId, merge: mergeMode(event), objectId: instance.id });
                } else if (meshReachable) {
                  onInstancePointerDown(instance.id, index, event);
                }
              }}
              onPointerMove={(event) => {
                if (!instancePickEnabled || (shadingFactor === 1 && world3dComponentOccluded(event.intersections, event.distance))) return;
                event.stopPropagation();
                const vertexId = targets.vertex && event.index !== undefined ? vertexPick?.vertexIds[event.index] : undefined;
                if (vertexId !== undefined) {
                  onComponentHover({ objectId: instance.id, mode: "vertex", id: vertexId });
                } else if (meshReachable) {
                  onInstancePointerMove(instance.id);
                }
              }}
              onPointerOut={() => { onInstancePointerMove(null); onComponentHover(null); }}
            >
              <pointsMaterial color={isPointOnly ? style.lineColor : colors.edge} size={WORLD_VERTEX_DOT_PX} sizeAttenuation={false} />
            </points>
          ) : null}
          {faceSelectedOverlay ? (
            <mesh geometry={faceSelectedOverlay} raycast={() => null}>
              <meshBasicMaterial color={subElementPaint.faceSelect} transparent opacity={0.62} side={DoubleSide} depthWrite={false} polygonOffset polygonOffsetFactor={-2} />
            </mesh>
          ) : null}
          {faceHoveredOverlay ? (
            <mesh geometry={faceHoveredOverlay} raycast={() => null}>
              <meshBasicMaterial color={subElementPaint.faceHover} transparent opacity={0.48} side={DoubleSide} depthWrite={false} polygonOffset polygonOffsetFactor={-3} />
            </mesh>
          ) : null}
          {facePreviewOverlay ? (
            <mesh geometry={facePreviewOverlay} raycast={() => null}>
              <meshBasicMaterial color={subElementPaint.faceHover} transparent opacity={0.36} side={DoubleSide} depthWrite={false} polygonOffset polygonOffsetFactor={-4} />
            </mesh>
          ) : null}
          {edgeSelectedOverlay ? <WorldWideEdges geometry={edgeSelectedOverlay} color={subElementPaint.edgeSelect} width={subElementPaint.edgeWidth} renderOrder={3} /> : null}
          {edgeHoveredOverlay ? <WorldWideEdges geometry={edgeHoveredOverlay} color={subElementPaint.edgeHover} width={subElementPaint.edgeWidth} renderOrder={4} /> : null}
          {edgePreviewOverlay ? <WorldWideEdges geometry={edgePreviewOverlay} color={subElementPaint.edgeHover} width={Math.min(2, subElementPaint.edgeWidth)} renderOrder={3} /> : null}
          {vertexSelectedOverlay ? (
            <points geometry={vertexSelectedOverlay} raycast={() => null}>
              <pointsMaterial color={subElementPaint.vertexSelect} size={subElementPaint.vertexMarkPx} sizeAttenuation={false} depthTest={false} />
            </points>
          ) : null}
          {vertexHoveredOverlay ? (
            <points geometry={vertexHoveredOverlay} raycast={() => null}>
              <pointsMaterial color={subElementPaint.vertexHover} size={subElementPaint.vertexMarkPx} sizeAttenuation={false} depthTest={false} />
            </points>
          ) : null}
          {vertexPreviewOverlay ? (
            <points geometry={vertexPreviewOverlay} raycast={() => null}>
              <pointsMaterial color={subElementPaint.vertexHover} size={subElementPaint.vertexMarkPx} sizeAttenuation={false} depthTest={false} />
            </points>
          ) : null}
        </>
      ) : meshRecord?.url ? (
        <group
          onPointerDown={(event) => {
            if (!world3dPressIsForPartV1(event)) return;
            if (instancePickEnabled && targets.face && world3dGlbHitFaceId(event.object, event.faceIndex) !== undefined) return;
            if (!wholePickEnabled && !(lockedClickClears && meshReachable)) return;
            event.stopPropagation();
            onInstancePointerDown(instance.id, index, event);
          }}
          onClick={(event) => {
            if (!instancePickEnabled || !targets.face) return;
            const faceId = world3dGlbHitFaceId(event.object, event.faceIndex);
            if (faceId === undefined) return;
            event.stopPropagation();
            onWorldPick({ granularity: "face", id: faceId, merge: mergeMode(event), objectId: instance.id });
          }}
          onPointerMove={(event) => {
            if (instancePickEnabled && targets.face) {
              const faceId = world3dGlbHitFaceId(event.object, event.faceIndex);
              if (faceId !== undefined) {
                event.stopPropagation();
                onComponentHover({ objectId: instance.id, mode: "face", id: faceId });
                return;
              }
            }
            if (!wholePickEnabled) return;
            event.stopPropagation();
            onInstancePointerMove(instance.id);
          }}
          onPointerOut={() => {
            onInstancePointerMove(null);
            onComponentHover(null);
          }}
        >
          <WorldMeshAsset url={meshRecord.url} resetCache={resetWorldGlbCache} retainSource={retainWorldGlbSource} canCancelSource={worldGlbSourceCanCancel} openSource={openWorldGlbSource}>
            <GlbInstanceMesh
              onDraw={reportGlbDraw}
              key={worldMeshMaterialRevision(styleKind)}
              url={meshRecord.url}
              color={glbColor}
              emissive={glbEmissive}
              emissiveIntensity={glbEmissiveIntensity}
              opacity={style.opacity}
              borderColor={environmentMaterial?.stroke ?? palette.neutral.lineColor}
              material={environmentMaterial}
              shadowEnabled={environmentShadowEnabled}
              revision={styleKind}
              pickEnabled={instancePickEnabled && (meshReachable || targets.face === true)}
              subElements={
                targets.face || targets.vertex || selectedFaceIds.size > 0 || selectedVertexIds.size > 0 || hoveredFaceId !== undefined || hoveredVertexId !== undefined
                  ? (mesh) => (
                      <GlbSubElementLayer
                        mesh={mesh}
                        instanceId={instance.id}
                        targets={targets}
                        pickEnabled={instancePickEnabled}
                        meshReachable={meshReachable}
                        hoveredFaceId={hoveredFaceId}
                        hoveredVertexId={hoveredVertexId}
                        selectedFaceIds={selectedFaceIds}
                        selectedVertexIds={selectedVertexIds}
                        subElementPaint={subElementPaint}
                        mergeMode={mergeMode}
                        onWorldPick={onWorldPick}
                        onComponentHover={onComponentHover}
                        onInstancePointerMove={onInstancePointerMove}
                      />
                    )
                  : undefined
              }
            />
          </WorldMeshAsset>
        </group>
      ) : (
        <mesh
          castShadow
          receiveShadow
          raycast={worldInstanceMeshRaycast(wholePickEnabled, sceneHostPort.three.Mesh.prototype.raycast)}
          onPointerDown={(event) => {
            if (!world3dPressIsForPartV1(event) || (!wholePickEnabled && !(lockedClickClears && meshReachable))) return;
            event.stopPropagation();
            onInstancePointerDown(instance.id, index, event);
          }}
        >
          <boxGeometry args={[1, 1, 1]} />
          <meshStandardMaterial key={worldMeshMaterialRevision(styleKind)} {...WORLD_SURFACE_DEPTH_OFFSET} color={style.meshColor} metalness={0} roughness={1} emissive={style.meshColor} emissiveIntensity={style.emissiveIntensity} transparent={style.opacity < 1} opacity={style.opacity} depthWrite={style.opacity >= 1} />
        </mesh>
      )}
    </group>
  );
});

//#endregion WorldSceneParsing
//#region WorldInstancesLayer
export const WORLD_INSTANCE_UNIT_SCALE: readonly [number, number, number] = [1, 1, 1];

/** 🧩️ Shared empty selection for instances without selected components. */
export const WORLD_NO_COMPONENT_IDS: ReadonlySet<number> = new Set<number>();
const WORLD_INSTANCE_POSITIONS = new WeakMap<WorldInstanceRecord, readonly [number, number, number]>();

/** 📍️ The authored position, or a stable fallback that follows the instance index. */
export function worldInstancePosition(instance: WorldInstanceRecord, index: number): readonly [number, number, number] {
  if (instance.position) return instance.position;
  const x = instance.x ?? index, y = instance.y ?? 0, z = instance.z ?? 0;
  const previous = WORLD_INSTANCE_POSITIONS.get(instance);
  if (previous && previous[0] === x && previous[1] === y && previous[2] === z) return previous;
  const position: readonly [number, number, number] = [x, y, z];
  WORLD_INSTANCE_POSITIONS.set(instance, position);
  return position;
}

/** ✂️ Marks an instance root: the section plane clips the materials under these groups and nothing else. */
const WORLD_INSTANCE_ROOT_USER_DATA = { world3dInstanceRoot: true } as const;
/** 🔦️ Marks the outline of a selected element drawn over everything, so it is found behind other elements. */
const WORLD_SELECTION_HALO_USER_DATA = { world3dSelectionHalo: true } as const;
const WORLD_INSTANCE_QUATERNION = new WeakMap<WorldInstanceRecord, Quaternion>();

/** 🪪️ One `Quaternion` per instance record object, so an unchanged record (kept by `advanceWorldInstanceResidency`) hands its
 * memoized `WorldInstanceNode` the same prop instead of a fresh object per render. */
export function worldInstanceQuaternion(instance: WorldInstanceRecord): Quaternion | undefined {
  const rotation = instance.rotation;
  if (!rotation) return undefined;
  let quaternion = WORLD_INSTANCE_QUATERNION.get(instance);
  if (!quaternion) {
    quaternion = new Quaternion(rotation[0], rotation[1], rotation[2], rotation[3]);
    WORLD_INSTANCE_QUATERNION.set(instance, quaternion);
  }
  return quaternion;
}
//#endregion WorldInstancesLayer
//#endregion 🔖️World3dHost
