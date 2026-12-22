/** 🎨️ The colour of one facet: linear light in, sRGB out, without a filmic curve. */
import * as THREE from "three";
import type { IconRenderLights, IconRenderRequest } from "@semio-tech/ui-styling";

export type Vector = readonly [number, number, number];

/** 🖌️ An encoded sRGB colour and its opacity. */
export interface Paint {
  readonly color: string;
  readonly opacity: number;
}

/** 🧪️ The surface values of one material in linear light. */
export interface SurfaceColor {
  readonly base: Vector;
  readonly emissive: Vector;
  readonly lit: boolean;
  readonly opacity: number;
}

const linear = (color: THREE.Color, scale = 1): Vector => [color.r * scale, color.g * scale, color.b * scale];

/** 🪣️ Reads colour, emission, lighting participation and opacity from a three.js material. */
export function surfaceColor(material: THREE.Material): SurfaceColor {
  const { color, emissive, emissiveIntensity, isMeshBasicMaterial } = material as THREE.MeshStandardMaterial & { isMeshBasicMaterial?: boolean };
  return {
    base: color ? linear(color) : [1, 1, 1],
    emissive: emissive ? linear(emissive, emissiveIntensity ?? 1) : [0, 0, 0],
    lit: isMeshBasicMaterial !== true,
    opacity: Math.min(1, Math.max(0, material.opacity)),
  };
}

/** ☀️ Sun position on a sphere from azimuth/elevation degrees, see https://en.wikipedia.org/wiki/Horizontal_coordinate_system. */
export function sunPositionFromAzimuthElevation(azimuthDeg: number, elevationDeg: number, distance = 120): [number, number, number] {
  const az = (azimuthDeg * Math.PI) / 180;
  const el = (elevationDeg * Math.PI) / 180;
  return [Math.cos(el) * Math.cos(az) * distance, Math.cos(el) * Math.sin(az) * distance, Math.sin(el) * distance];
}

/** 🌞️ Lights facets of one request. */
export class FacetPainter {
  private readonly ambient: Vector;
  private readonly sun: Vector;
  private readonly direction: Vector;
  private readonly style: "shaded" | "flat" | "tones";
  private readonly steps: number;
  private readonly encoded = new Map<string, string>();
  private readonly scratch = new THREE.Color();

  constructor(lights: IconRenderLights, direction: Vector, drawing: NonNullable<IconRenderRequest["drawing"]>) {
    this.ambient = linear(new THREE.Color(lights.ambientColor), lights.ambientIntensity);
    this.sun = linear(new THREE.Color(lights.sunColor), lights.sunIntensity);
    const length = Math.hypot(...direction) || 1;
    this.direction = [direction[0] / length, direction[1] / length, direction[2] / length];
    this.style = drawing.fillStyle ?? "shaded";
    this.steps = Math.min(16, Math.max(2, Math.floor(drawing.fillTones ?? 3))) - 1;
  }

  /** 🔆️ The sRGB colour of a facet with a unit normal; `tint` is a vertex colour in linear light. */
  facet(surface: SurfaceColor, tint: Vector | undefined, x: number, y: number, z: number): string {
    const base: Vector = tint ? [surface.base[0] * tint[0], surface.base[1] * tint[1], surface.base[2] * tint[2]] : surface.base;
    if (this.style === "flat" || !surface.lit) return this.encode(base[0], base[1], base[2]);
    let amount = Math.max(0, x * this.direction[0] + y * this.direction[1] + z * this.direction[2]);
    if (this.style === "tones") amount = Math.round(amount * this.steps) / this.steps;
    return this.encode(
      base[0] * (this.ambient[0] + this.sun[0] * amount) + surface.emissive[0],
      base[1] * (this.ambient[1] + this.sun[1] * amount) + surface.emissive[1],
      base[2] * (this.ambient[2] + this.sun[2] * amount) + surface.emissive[2],
    );
  }

  private encode(red: number, green: number, blue: number): string {
    const key = `${red},${green},${blue}`;
    let color = this.encoded.get(key);
    if (color === undefined) {
      this.scratch.setRGB(Math.min(1, red), Math.min(1, green), Math.min(1, blue));
      color = `#${this.scratch.getHexString()}`;
      this.encoded.set(key, color);
    }
    return color;
  }
}
