/** 🧬️ The effects and retouch brushes of `🔣️.json`. */
export type Rgba = readonly [number, number, number, number];
export type Channel = "rgb" | "red" | "green" | "blue";
export type TonalRange = "shadows" | "midtones" | "highlights" | "all";
export type Balance = readonly [number, number, number];
export type GradientStop = { at: number; color: Rgba };

export type Effect =
  | { kind: "levels"; channel: Channel; inputBlack: number; inputWhite: number; gamma: number; outputBlack: number; outputWhite: number }
  | { kind: "curves"; channel: Channel; points: readonly (readonly [number, number])[] }
  | { kind: "hueSaturation"; hue: number; saturation: number; lightness: number }
  | { kind: "colorBalance"; shadows: Balance; midtones: Balance; highlights: Balance; preserveLuminosity: boolean }
  | { kind: "threshold"; level: number }
  | { kind: "posterize"; levels: number }
  | { kind: "noise"; seed: number; amount: number; distribution: "uniform" | "gaussian"; monochrome: boolean }
  | { kind: "gradient"; shape: "linear" | "radial"; start: readonly [number, number]; end: readonly [number, number]; stops: readonly GradientStop[]; dither: boolean; opacity: number }
  | { kind: "exposure"; exposure: number; offset: number; gamma: number }
  | { kind: "vibrance"; vibrance: number; saturation: number }
  | { kind: "lut"; size: number; table: Uint8Array; amount: number };

export type Retouch =
  | { kind: "clone"; offset: readonly [number, number] }
  | { kind: "heal"; offset: readonly [number, number] }
  | { kind: "smudge" }
  | { kind: "dodge" | "burn"; range: TonalRange };

export type Stroke = { points: readonly (readonly [number, number])[]; size: number; hardness: number; strength: number };
