/** 👁️ Colour vision deficiency simulation; twin of the Rust module. Machado, Oliveira and Fernandes 2009, severity 1.0: <https://www.inf.ufrgs.br/~oliveira/pubs_files/CVD_Simulation/CVD_Simulation.html>. */
import { encodedChannel, linearChannel, type Rgb } from "../🌈️spaces/🟦️.ts";

/** 📏️ The most pixels one job takes. */
export const VISION_PIXEL_LIMIT = 1 << 24;

/** 👁️ Red, green or blue cone deficiency (Machado), or no colour vision (relative luminance). */
export type Deficiency = "protan" | "deutan" | "tritan" | "achroma";
/** 🧮️ A row-major matrix over linear RGB. */
export type VisionMatrix = readonly (readonly [number, number, number])[];

const IDENTITY: VisionMatrix = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const FULL: Readonly<Record<Deficiency, VisionMatrix>> = {
  protan: [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
  deutan: [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.01182, 0.04294, 0.968881]],
  tritan: [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.3039]],
  achroma: [[0.2126, 0.7152, 0.0722], [0.2126, 0.7152, 0.0722], [0.2126, 0.7152, 0.0722]],
};

/** 🧮️ The matrix at `severity` 0 (identity) to 1: a linear blend with the severity 1.0 matrix, not the paper's intermediate tables. */
export function visionMatrix(deficiency: Deficiency, severity: number): VisionMatrix {
  const t = Number.isFinite(severity) ? Math.min(1, Math.max(0, severity)) : 0;
  return FULL[deficiency].map((row, index) => [0, 1, 2].map(column => IDENTITY[index]![column]! * (1 - t) + row[column]! * t) as [number, number, number]);
}

/** 🪄️ The 20 `values` of an SVG `feColorMatrix`, to be used with `color-interpolation-filters="linearRGB"`. */
export function feColorMatrix(matrix: VisionMatrix): number[] {
  return [...matrix.flatMap(row => [...row, 0, 0]), 0, 0, 0, 1, 0];
}

function apply(matrix: VisionMatrix, r: number, g: number, b: number): [number, number, number] {
  return matrix.map(row => encodedChannel(Math.min(1, Math.max(0, row[0] * r + row[1] * g + row[2] * b)))) as [number, number, number];
}

/** 👁️ One sRGB colour as seen. */
export function simulateColour(deficiency: Deficiency, severity: number, rgb: Rgb): Rgb {
  const linear = (value: number): number => linearChannel(Math.min(1, Math.max(0, value)));
  return apply(visionMatrix(deficiency, severity), linear(rgb[0]), linear(rgb[1]), linear(rgb[2]));
}

export type VisionRefusal = "shape" | "tooLarge" | "cancelled" | "incomplete";

export interface VisionProgress {
  readonly completed: number;
  readonly total: number;
  readonly done: boolean;
}

/** 🧵️ A resumable simulation of straight-alpha RGBA8 pixels in place; alpha stays. */
export class VisionJob {
  private pixels: Uint8Array;
  private readonly matrix: VisionMatrix;
  private completed = 0;
  private cancelled = false;
  private readonly linear = Array.from({ length: 256 }, (_, byte) => linearChannel(byte / 255));

  private constructor(pixels: Uint8Array, matrix: VisionMatrix) {
    this.pixels = pixels;
    this.matrix = matrix;
  }

  static create(pixels: Uint8Array, deficiency: Deficiency, severity: number): VisionJob | { readonly refusal: VisionRefusal } {
    if (pixels.length % 4 !== 0) return { refusal: "shape" };
    if (pixels.length / 4 > VISION_PIXEL_LIMIT) return { refusal: "tooLarge" };
    return new VisionJob(pixels, visionMatrix(deficiency, severity));
  }

  /** ⏱️ Simulates at most `maximum` further pixels. */
  advance(maximum: number): VisionProgress | { readonly refusal: VisionRefusal } {
    if (this.cancelled) return { refusal: "cancelled" };
    const total = this.pixels.length / 4;
    const end = Math.min(total, this.completed + Math.max(0, Math.floor(maximum)));
    for (let offset = this.completed * 4; offset < end * 4; offset += 4) {
      const seen = apply(this.matrix, this.linear[this.pixels[offset]!]!, this.linear[this.pixels[offset + 1]!]!, this.linear[this.pixels[offset + 2]!]!);
      for (let index = 0; index < 3; index++) this.pixels[offset + index] = Math.round(seen[index]! * 255);
    }
    this.completed = end;
    return { completed: end, total, done: end === total };
  }

  cancel(): void {
    this.cancelled = true;
    this.pixels = new Uint8Array();
    this.completed = 0;
  }

  /** 📤️ The simulated pixels of a completed job. */
  finish(): Uint8Array | { readonly refusal: VisionRefusal } {
    if (this.cancelled) return { refusal: "cancelled" };
    return this.completed * 4 < this.pixels.length ? { refusal: "incomplete" } : this.pixels;
  }
}
