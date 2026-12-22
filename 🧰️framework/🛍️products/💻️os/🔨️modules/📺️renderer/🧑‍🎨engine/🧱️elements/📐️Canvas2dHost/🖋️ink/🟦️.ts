/** 🖋️ Canvas inks: the semantic paints a canvas record names instead of literal channels, resolved against the active theme and kept legible on the canvas surface. Rust twin: `🖋️ink/🦀️.rs`. */
import { activeUiTheme, contrastRatioRgba, currentStylingAppearanceName, resolveThemeAppearancePalettes, WCAG_AA_CONTRAST, type Rgba8, type StylingAppearanceName, type ThemePaletteGroup, type UiTheme } from "@semio-tech/ui-styling";

export type CanvasInkRole = "surface" | "foreground" | "muted" | "accent" | "info" | "success" | "warning" | "danger";

export type CanvasInk = { readonly role: CanvasInkRole; readonly alpha?: number };

export type CanvasInkPalette = Readonly<Record<CanvasInkRole, Rgba8>>;

export const CANVAS_INK_SOURCES: Readonly<Record<CanvasInkRole, readonly [group: ThemePaletteGroup, paint: string]>> = {
  surface: ["board", "rasterClear"],
  foreground: ["chrome", "foreground"],
  muted: ["chrome", "mutedForeground"],
  accent: ["chrome", "accent"],
  info: ["outcome", "infoInk"],
  success: ["outcome", "successInk"],
  warning: ["outcome", "warningInk"],
  danger: ["outcome", "errorInk"],
};

const MIX_STEPS = 16;

/** 🔦️ `ink` while it reaches the WCAG AA text contrast on `surface`, else the first of sixteen mixes toward black or white (whichever contrasts the surface more) that does. */
export function legibleInk(ink: Rgba8, surface: Rgba8): Rgba8 {
  const black: Rgba8 = [0, 0, 0, 255];
  const white: Rgba8 = [255, 255, 255, 255];
  const pole = contrastRatioRgba(black, surface) >= contrastRatioRgba(white, surface) ? black : white;
  for (let step = 0; step < MIX_STEPS; step += 1) {
    const mixed = [0, 1, 2].map((channel) => Math.round(ink[channel]! + ((pole[channel]! - ink[channel]!) * step) / MIX_STEPS));
    const candidate: Rgba8 = [mixed[0]!, mixed[1]!, mixed[2]!, 255];
    if (contrastRatioRgba(candidate, surface) >= WCAG_AA_CONTRAST) return candidate;
  }
  return pole;
}

const palettesByTheme = new WeakMap<UiTheme, Map<StylingAppearanceName, ReturnType<typeof resolveThemeAppearancePalettes>>>();

/** 🗂️ The resolved paint groups of the active theme in the current appearance, resolved once per theme and appearance. */
export function activeCanvasPalettes(theme: UiTheme = activeUiTheme(), appearance: StylingAppearanceName = currentStylingAppearanceName()): ReturnType<typeof resolveThemeAppearancePalettes> {
  let byAppearance = palettesByTheme.get(theme);
  if (!byAppearance) palettesByTheme.set(theme, (byAppearance = new Map()));
  let palettes = byAppearance.get(appearance);
  if (!palettes) byAppearance.set(appearance, (palettes = resolveThemeAppearancePalettes(theme, appearance)));
  return palettes;
}

/** 🎨️ Every canvas ink of `theme` in `appearance`. */
export function readCanvasInkPalette(theme?: UiTheme, appearance?: StylingAppearanceName): CanvasInkPalette {
  const palettes = activeCanvasPalettes(theme, appearance);
  const read = (role: CanvasInkRole) => palettes[CANVAS_INK_SOURCES[role][0]][CANVAS_INK_SOURCES[role][1]]!;
  const surface = read("surface");
  return Object.fromEntries((Object.keys(CANVAS_INK_SOURCES) as CanvasInkRole[]).map((role) => [role, role === "surface" ? surface : legibleInk(read(role), surface)])) as CanvasInkPalette;
}

/** 🖌️ The CSS paint of `ink` with its alpha times `opacity`; the slate fallback for an unknown role. */
export function canvasInkCss(palette: CanvasInkPalette, ink: CanvasInk, opacity = 1): string {
  const [r, g, b] = palette[ink.role] ?? [148, 163, 184];
  return `rgba(${r}, ${g}, ${b}, ${(ink.alpha ?? 1) * opacity})`;
}
