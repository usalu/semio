/** 🖼️ Ramp textures and per-mode vertex coordinates for terrain tiles, built from the surface terrain display catalog. */
import { BufferAttribute, type BufferGeometry, CanvasTexture, ClampToEdgeWrapping, SRGBColorSpace } from "@semio-tech/ui-react";
import { terrainColour, terrainColourRamp, terrainHillshade, type TerrainColourRamp, type TerrainDisplayMode, type TerrainSun } from "../../../../../../../../🔨️modules/🗺️surface/🏔️terrain/🎨️display/🟦️.ts";

const COMPASS_TEXTURE_SIZE = 128;
const canvases = new Map<string, HTMLCanvasElement>();

export type TerrainTileRampPayload = {
  readonly uvs: number[];
  readonly slopeUvs: number[];
  readonly aspectUvs: number[];
  readonly hillshadeUvs: number[];
};

const attributeName = (mode: TerrainDisplayMode): string => `ramp-${mode}`;

/** 📎️ Keeps every mode's coordinates on the geometry, so switching the display never rebuilds a mesh. */
export function attachTerrainRamps(geometry: BufferGeometry, mesh: TerrainTileRampPayload): void {
  const ramps: readonly (readonly [TerrainDisplayMode, number[]])[] = [["elevation", mesh.uvs], ["slope", mesh.slopeUvs], ["aspect", mesh.aspectUvs], ["hillshade", mesh.hillshadeUvs]];
  for (const [mode, uvs] of ramps) geometry.setAttribute(attributeName(mode), new BufferAttribute(new Float32Array(uvs), 2));
  showTerrainRamp(geometry, "elevation");
}

export function showTerrainRamp(geometry: BufferGeometry, mode: TerrainDisplayMode): void {
  const attribute = geometry.getAttribute(attributeName(mode));
  if (attribute) geometry.setAttribute("uv", attribute);
}

/** ☀️ Rewrites a tile's hillshade coordinates from its normals, so a new sun needs no new mesh; false for a flattened tile, whose normals no longer tell its slopes. */
export function relightTerrainRamp(geometry: BufferGeometry, exaggeration: number, sun: TerrainSun): boolean {
  const normals = geometry.getAttribute("normal");
  const ramp = geometry.getAttribute(attributeName("hillshade")) as BufferAttribute | undefined;
  if (!(exaggeration > 0) || !normals || !ramp) return false;
  for (let vertex = 0; vertex < ramp.count; vertex += 1) {
    const east = normals.getX(vertex) / exaggeration;
    const north = normals.getY(vertex) / exaggeration;
    const up = normals.getZ(vertex);
    const length = Math.hypot(east, north, up);
    ramp.setY(vertex, terrainHillshade([east / length, north / length, up / length], sun));
  }
  ramp.needsUpdate = true;
  return true;
}

function rampCanvas(mode: TerrainDisplayMode, ramp: TerrainColourRamp): HTMLCanvasElement {
  const key = `${mode} ${ramp.id}`;
  const cached = canvases.get(key);
  if (cached) return cached;
  const canvas = document.createElement("canvas");
  canvas.width = mode === "aspect" ? COMPASS_TEXTURE_SIZE : 2;
  canvas.height = mode === "aspect" ? COMPASS_TEXTURE_SIZE : 256;
  const context = canvas.getContext("2d");
  if (context && mode === "aspect") {
    const image = context.createImageData(canvas.width, canvas.height);
    for (let y = 0; y < canvas.height; y += 1) {
      for (let x = 0; x < canvas.width; x += 1) {
        image.data.set([...terrainColour(mode, ramp, (x + 0.5) / canvas.width, 1 - (y + 0.5) / canvas.height), 255], (y * canvas.width + x) * 4);
      }
    }
    context.putImageData(image, 0, 0);
  } else if (context) {
    const gradient = context.createLinearGradient(0, canvas.height, 0, 0);
    const stops = mode === "hillshade" ? [[0, "#000000"], [1, "#ffffff"]] as const : ramp.stops;
    for (const [offset, colour] of stops) gradient.addColorStop(offset, colour);
    context.fillStyle = gradient;
    context.fillRect(0, 0, canvas.width, canvas.height);
  }
  if (context) canvases.set(key, canvas);
  return canvas;
}

export function createTerrainRampTexture(mode: TerrainDisplayMode, rampId: string): CanvasTexture {
  const texture = new CanvasTexture(rampCanvas(mode, terrainColourRamp(rampId)));
  texture.colorSpace = SRGBColorSpace;
  texture.wrapS = ClampToEdgeWrapping;
  texture.wrapT = ClampToEdgeWrapping;
  texture.needsUpdate = true;
  return texture;
}
