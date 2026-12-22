/** 🖍️ Raster half of the icon drawing: three.js surfaces at exact size below the vector drawing's own lines, composited on a canvas. */
import * as THREE from "three";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import type { IconDrawingSection } from "../🖋️drawing/📤️svg/🟦️.ts";

/** 🗺️ How one raster request splits into surfaces, vector sections and a background. */
export interface IconRasterPlan {
  readonly surfaces: boolean;
  readonly surfaceOpacity: number;
  readonly background: string | null;
  readonly ellipse: boolean;
  readonly sections: readonly IconDrawingSection[];
}

/** 🧮️ Surfaces are lit by the GPU unless the drawing restyles fills, which only the vector drawing can show. */
export function iconRasterPlan(request: Pick<IconRenderRequest, "background" | "drawing" | "shape">): IconRasterPlan {
  const drawing = request.drawing ?? {};
  const opacity = drawing.fillOpacity ?? 1;
  const restyled = drawing.layerMappings?.some((mapping) => mapping.fillColor !== undefined || mapping.visible === false) === true;
  const surfaces = drawing.fill !== false && opacity > 0 && (drawing.fillStyle ?? "shaded") === "shaded" && drawing.fillColor === undefined && !restyled;
  const background = request.background?.trim();
  const lines = ["hidden-lines", "visible-lines", "outline-lines"] as const;
  return {
    surfaces,
    surfaceOpacity: Math.min(Math.max(opacity, 0), 1),
    background: drawing.background !== false && background && !["transparent", "none"].includes(background.toLowerCase()) ? background : null,
    ellipse: request.shape === "ellipse",
    sections: surfaces ? lines : ["fills", ...lines],
  };
}

function diffuseMaterial(source: THREE.Material): THREE.MeshLambertMaterial {
  const { color, map, vertexColors, emissive, emissiveIntensity, emissiveMap, opacity, transparent, alphaTest, side, visible } = source as THREE.MeshStandardMaterial;
  const material = new THREE.MeshLambertMaterial({ map: map ?? null, vertexColors, emissiveMap: emissiveMap ?? null, opacity, transparent, alphaTest, side, visible, flatShading: true });
  if (color) material.color.copy(color);
  if (emissive) material.emissive.copy(emissive);
  material.emissiveIntensity = emissiveIntensity ?? 1;
  return material;
}

/**
 * 💡️ The anti-aliased surfaces of a shot, one image pixel per requested pixel:
 * `(ambient + sun · max(n·l, 0)) · diffuse + emissive`, linear, without tone mapping.
 */
export function renderIconSurfaces(scene: THREE.Scene, camera: THREE.Camera, width: number, height: number, shadowEnabled: boolean): HTMLCanvasElement {
  const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true });
  const restores: (() => void)[] = [];
  try {
    renderer.setPixelRatio(1);
    renderer.setSize(width, height);
    renderer.shadowMap.enabled = shadowEnabled;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    scene.traverse((object) => {
      if (object instanceof THREE.Mesh) {
        const original: THREE.Material | THREE.Material[] = object.material;
        const replaced = Array.isArray(original) ? original.map(diffuseMaterial) : diffuseMaterial(original);
        object.material = replaced;
        restores.push(() => {
          object.material = original;
          for (const material of [replaced].flat()) material.dispose();
        });
      } else if (object instanceof THREE.Light) {
        const { intensity } = object;
        object.intensity = intensity * Math.PI;
        restores.push(() => void (object.intensity = intensity));
      } else if (object instanceof THREE.Line || object instanceof THREE.Points || object instanceof THREE.Sprite) {
        const { visible } = object;
        object.visible = false;
        restores.push(() => void (object.visible = visible));
      }
    });
    renderer.render(scene, camera);
    const surfaces = document.createElement("canvas");
    surfaces.width = width;
    surfaces.height = height;
    iconRasterContext(surfaces).drawImage(renderer.domElement, 0, 0);
    return surfaces;
  } finally {
    for (const restore of restores) restore();
    renderer.dispose();
  }
}

function iconRasterContext(canvas: HTMLCanvasElement): CanvasRenderingContext2D {
  const context = canvas.getContext("2d");
  if (!context) throw new Error("2d canvas unavailable");
  return context;
}

/** 🧅️ Paints background, surfaces and vector drawing at 1:1 and masks the ellipse once; the PNG keeps straight alpha. */
export async function composeIconRaster(plan: IconRasterPlan, surfaces: CanvasImageSource | null, vectorMarkup: string, width: number, height: number): Promise<string> {
  const vector = new Image();
  vector.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(vectorMarkup)}`;
  await vector.decode();
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = iconRasterContext(canvas);
  if (plan.background) {
    context.fillStyle = plan.background;
    context.fillRect(0, 0, width, height);
  }
  if (surfaces) {
    context.globalAlpha = plan.surfaceOpacity;
    context.drawImage(surfaces, 0, 0);
    context.globalAlpha = 1;
  }
  context.drawImage(vector, 0, 0, width, height);
  if (plan.ellipse) {
    context.globalCompositeOperation = "destination-in";
    context.beginPath();
    context.ellipse(width / 2, height / 2, width / 2, height / 2, 0, 0, Math.PI * 2);
    context.fill();
  }
  return canvas.toDataURL("image/png");
}
