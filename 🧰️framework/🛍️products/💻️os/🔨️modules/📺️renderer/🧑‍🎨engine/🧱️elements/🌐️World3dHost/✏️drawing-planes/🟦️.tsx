import { useEffect, useMemo, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { useThree } from "@react-three/fiber";
import { Html } from "@react-three/drei/web/Html.js";
import { BufferAttribute, BufferGeometry, CanvasTexture, DoubleSide, MeshBasicMaterial, SRGBColorSpace } from "three";
import { ShellFaultNotice } from "../../🐚️Shell/🧯️fault-boundary/🟦️.tsx";
import { shellLabel } from "../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { useCanvasAppearanceSync } from "@semio-tech/ui-react";
import { canvasContentBox, canvasImageSource, drawSceneNode, paintCompositedLayers, type CanvasSceneNode } from "../../📐️Canvas2dHost/🎨️paint/🟦️.ts";
import { canvasTextBoundsV1 } from "../../📐️Canvas2dHost/📷️text-framing/🟦️.ts";
import { worldDrawingAlphaHitV1 } from "./🟦️.ts";
import { readCanvasInkPalette } from "../../📐️Canvas2dHost/🖋️ink/🟦️.ts";
import { isWorldDrawingRectV1, mergeWorldDrawingBoundsV1, worldDrawingCornersV1, worldDrawingPlanesV1, type WorldDrawingBounds, type WorldDrawingPlane, type WorldDrawingRect } from "../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🌐️world3d/✏️drawing-plane/🟦️.ts";

type SelectionModifiers = { readonly shiftKey?: boolean; readonly ctrlKey?: boolean; readonly metaKey?: boolean };
type DrawingPlanePorts = {
  readonly appearanceRoot?: HTMLElement;
  readonly report: (id: string, bounds: WorldDrawingBounds | null) => void;
  readonly select: (id: string, modifiers: SelectionModifiers) => void;
};


const MAX_DRAWING_TEXTURE = 2048;
const DRAWING_UVS = new Float32Array([0, 1, 1, 1, 1, 0, 0, 0]);
const DRAWING_INDICES = new Uint16Array([0, 1, 2, 0, 2, 3]);

function measuredDrawingRect(ctx: CanvasRenderingContext2D, layers: readonly CanvasSceneNode[]): WorldDrawingRect | undefined {
  let left = Infinity, top = Infinity, right = -Infinity, bottom = -Infinity;
  for (const layer of layers) {
    const box = layer.text ? canvasTextBoundsV1(layer, ctx) : canvasContentBox([layer]);
    if (!box || !box.every(Number.isFinite)) continue;
    left = Math.min(left, box[0]);
    top = Math.min(top, box[1]);
    right = Math.max(right, box[2]);
    bottom = Math.max(bottom, box[3]);
  }
  if (!Number.isFinite(left)) return undefined;
  const padding = Math.max(right - left, bottom - top, 1) * 0.02;
  const bounds = [left - padding, top - padding, right + padding, bottom + padding];
  return isWorldDrawingRectV1(bounds) ? bounds : undefined;
}

/** 🎨️ Creates the same textured, alpha-pickable visual used by the world host. */
export function makeWorldDrawingPlaneVisualV1(plane: WorldDrawingPlane, appearanceRoot?: HTMLElement, invalidate: () => void = () => {}, onFault: (error: unknown) => void = () => {}) {
  const canvas = document.createElement("canvas"), ctx = canvas.getContext("2d");
  if (!ctx) return null;
  const layers = (plane.layers as readonly CanvasSceneNode[]).filter(layer => layer.visible !== false && layer.viewportAnchored !== true);
  if (!layers.length) return null;
  const rect = plane.bounds ?? measuredDrawingRect(ctx, layers);
  if (!rect) return null;
  const corners = worldDrawingCornersV1(plane, rect);
  if (!corners.every(corner => corner.every(value => Number.isFinite(Math.fround(value))))) return null;
  const [left, top, right, bottom] = rect;
  const width = right - left, height = bottom - top;
  const scale = Math.min(Math.max(1, window.devicePixelRatio || 1), MAX_DRAWING_TEXTURE / Math.max(width, height));
  canvas.width = Math.max(1, Math.ceil(width * scale));
  canvas.height = Math.max(1, Math.ceil(height * scale));
  const texture = new CanvasTexture(canvas);
  texture.colorSpace = SRGBColorSpace;
  const bounds = mergeWorldDrawingBoundsV1(null, corners.map(corner => [corner, corner]))!;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(corners.flat()), 3));
  geometry.setAttribute("uv", new BufferAttribute(DRAWING_UVS, 2));
  geometry.setIndex(new BufferAttribute(DRAWING_INDICES, 1));
  const material = new MeshBasicMaterial({ map: texture, side: DoubleSide, transparent: true, alphaTest: 1 / 255, depthWrite: true, toneMapped: false });
  const images = new Map<string, HTMLImageElement>(), surfaces: HTMLCanvasElement[] = [];
  let live = true;
  const draw = () => {
    if (!live) return;
    const inks = readCanvasInkPalette(undefined, appearanceRoot ? appearanceRoot.classList.contains("dark") ? "dark" : "light" : undefined);
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.setTransform(scale, 0, 0, scale, -left * scale, -top * scale);
    paintCompositedLayers(ctx, layers, (target, layer) => drawSceneNode(target, layer, images, scale, undefined, inks), (depth, width, height) => {
      const surface = surfaces[depth] ??= document.createElement("canvas");
      surface.width = width; surface.height = height;
      return surface.getContext("2d")!;
    });
    texture.needsUpdate = true;
    invalidate();
  };
  const dispose = () => {
    if (!live) return;
    live = false;
    for (const image of images.values()) image.removeEventListener("load", repaint);
    geometry.dispose(); material.dispose(); texture.dispose();
  };
  const repaint = () => {
    if (!live) return;
    try { draw(); } catch (error) { dispose(); onFault(error); }
  };
  try {
    for (const layer of layers) {
      const source = canvasImageSource(layer);
      if (!source || images.has(source)) continue;
      const image = new Image();
      images.set(source, image);
      image.addEventListener("load", repaint);
      image.src = source;
    }
    draw();
  } catch (error) {
    dispose();
    throw error;
  }
  return { plane, geometry, material, texture, bounds, width: canvas.width, height: canvas.height, hit: (u: number, v: number) => live && worldDrawingAlphaHitV1(ctx, canvas.width, canvas.height, u, v), dispose };

}

function DrawingPlane({ plane, appearanceRoot, report, select }: DrawingPlanePorts & { readonly plane: WorldDrawingPlane }) {
  const invalidate = useThree(state => state.invalidate);
  const [attempt, setAttempt] = useState(0);
  const [fault, setFault] = useState<Error | null>(null);
  const [picture, setPicture] = useState<ReturnType<typeof makeWorldDrawingPlaneVisualV1>>(null);
  const repaint = useRef<() => void>(() => {});
  useCanvasAppearanceSync(() => repaint.current(), true, appearanceRoot);
  useEffect(() => {
    let live = true, generation = 0;
    let current: ReturnType<typeof makeWorldDrawingPlaneVisualV1> = null;
    const refresh = async () => {
      const revision = ++generation;
      try {
        const fonts = [...new Set((plane.layers as readonly CanvasSceneNode[]).flatMap(layer => layer.text?.content && layer.text.fontFamily ? [layer.text.fontFamily] : []))];
        await Promise.allSettled(fonts.map(font => document.fonts?.load(`16px "${font}"`)));
        if (!live || revision !== generation) return;
        const next = makeWorldDrawingPlaneVisualV1(plane, appearanceRoot, invalidate, error => {
          if (live) setFault(error instanceof Error ? error : new Error(String(error)));
        });
        const previous = current;
        current = next;
        setPicture(next);
        setFault(null);
        previous?.dispose();
      } catch (error) {
        if (live && revision === generation) setFault(error instanceof Error ? error : new Error(String(error)));
      }
    };
    repaint.current = () => void refresh();
    void refresh();
    return () => { live = false; generation++; repaint.current = () => {}; current?.dispose(); };
  }, [appearanceRoot, invalidate, plane, attempt]);
  const bounds = !fault && picture?.plane === plane ? picture.bounds : null;
  useEffect(() => {
    if (!bounds) return;
    report(plane.id, bounds);
    return () => report(plane.id, null);
  }, [bounds, plane.id, report]);
  if (fault) return <Html fullscreen style={{ pointerEvents: "none" }}><div style={{ pointerEvents: "auto", position: "absolute", top: 0, left: 0, maxWidth: "min(24rem, 80%)" }}><ShellFaultNotice boundaryId={`world-drawing-${plane.id}`} fallbackLabel={shellLabel("ui.common.renderError")} message={fault.message} onRetry={() => { setFault(null); setPicture(null); setAttempt(value => value + 1); }} /></div></Html>;
  if (!picture || !bounds) return null;
  const middle = (axis: 0 | 1 | 2) => bounds[0][axis] / 2 + bounds[1][axis] / 2;
  const label = plane.label ?? plane.layers.map(layer => (layer as CanvasSceneNode).text?.content?.trim()).find(Boolean) ?? plane.id;
  return <>
    <mesh geometry={picture.geometry} material={picture.material} onPointerDown={event => {
      const uv = event.uv;
      if (!uv || !picture.hit(uv.x, uv.y)) return;
      event.stopPropagation();
      select(plane.interactionId, event.nativeEvent);
    }} />
    <Html position={[middle(0), middle(1), middle(2)]} center occlude>
      <button type="button" className="sr-only focus:not-sr-only focus:bg-background focus:text-foreground whitespace-nowrap" onPointerDown={event => event.stopPropagation()} onClick={event => {
        event.stopPropagation();
        select(plane.interactionId, event);
      }}>{label}</button>
    </Html>
  </>;
}

/** 🖼️ Projects the scene's authored 2D layers into World3d and exposes keyboard selection. */
export function WorldDrawingPlanesV1({ planesJson, ...ports }: DrawingPlanePorts & { readonly planesJson?: string | null }) {
  const planes = useMemo(() => worldDrawingPlanesV1(planesJson), [planesJson]);
  return <>{planes.map(plane => <DrawingPlane key={plane.id} plane={plane} {...ports} />)}</>;
}
