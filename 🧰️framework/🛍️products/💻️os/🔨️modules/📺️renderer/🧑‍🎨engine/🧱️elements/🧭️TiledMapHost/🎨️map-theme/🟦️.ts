/** 🎨️ TiledMapHost theme: the CSS color parsing and the canvas theme JSON the vello map renderer reads. */
import { MAP_VELLO_THEME_FALLBACK_RGBA } from "../📐️map-parsing/🟦️.ts";

//#region 🔖️TiledMapHost
//#region MapTheme
/** 🌈️ rgba8 of a computed `rgb()`, `rgba()` or `oklab()` colour (what `color-mix(in oklab, …)` computes to); `null` for anything else. */
export function parseMapCssColor(css: string): [number, number, number, number] | null {
  const match = css.match(/^(rgba?|oklab)\(([^()]*)\)$/u);
  if (!match) return null;
  const parts = match[2].split(/[\s,/]+/u).filter(Boolean).map((part) => (part.endsWith("%") ? Number(part.slice(0, -1)) / 100 : Number(part)));
  if (parts.length < 3 || parts.some(Number.isNaN)) return null;
  const byte = (value: number): number => Math.min(255, Math.max(0, Math.round(value)));
  const [first, second, third, alpha = 1] = parts;
  if (match[1] !== "oklab") return [byte(first), byte(second), byte(third), byte(alpha * 255)];
  const l = (first + 0.3963377774 * second + 0.2158037573 * third) ** 3;
  const m = (first - 0.1055613458 * second - 0.0638541728 * third) ** 3;
  const s = (first - 0.0894841775 * second - 1.291485548 * third) ** 3;
  const [red, green, blue] = [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s].map((linear) =>
    byte(255 * (linear <= 0.0031308 ? 12.92 * linear : 1.055 * linear ** (1 / 2.4) - 0.055)),
  );
  return [red, green, blue, byte(alpha * 255)];
}

/** 🔎️ The computed colour of `value` inside `scope`, the element that carries the theme. */
function mapProbeCssComputed(scope: Element, property: "color" | "backgroundColor", value: string): string {
  const el = document.createElement("span");
  const key = property === "color" ? "color" : "background-color";
  el.setAttribute("style", `${key}:${value};position:absolute;left:0;top:0;visibility:hidden;pointer-events:none`);
  scope.appendChild(el);
  const out = getComputedStyle(el)[property];
  el.remove();
  return out;
}

/** 🎨️ The map colours of the shell around `within`, or of the page outside any shell. */
export function serializeMapCanvasThemeJson(within?: Element | null): string {
  const scope = within?.closest(".semio-scope") ?? document.documentElement;
  const fb = MAP_VELLO_THEME_FALLBACK_RGBA;
  const pc = (prop: "color" | "backgroundColor", expr: string, fall: [number, number, number, number]): number[] => {
    const read = parseMapCssColor(mapProbeCssComputed(scope, prop, expr));
    return [...(read && read[3] > 0 ? read : fall)];
  };
  return JSON.stringify({
    surfaceClear: pc("backgroundColor", "var(--base)", fb.surfaceClear),
    landFill: pc("backgroundColor", "color-mix(in oklab, var(--color-muted-foreground) 32%, var(--base))", fb.landFill),
    landStroke: pc("color", "color-mix(in oklab, var(--color-muted-foreground) 42%, transparent)", fb.landStroke),
    labelFill: pc("color", "var(--foreground)", fb.labelFill),
    labelHalo: pc("backgroundColor", "var(--base)", fb.labelHalo),
    regionFill: pc("backgroundColor", "color-mix(in oklab, var(--color-secondary) 22%, transparent)", fb.regionFill),
    regionStroke: pc("color", "var(--color-secondary)", fb.regionStroke),
    routeStroke: pc("color", "var(--color-tertiary)", fb.routeStroke),
    positionFill: pc("backgroundColor", "var(--color-active-base)", fb.positionFill),
    positionStroke: pc("color", "var(--color-active-foreground)", fb.positionStroke),
    selectionStroke: pc("color", "var(--color-active-base)", fb.selectionStroke),
    hoverStroke: pc("color", "var(--color-secondary)", fb.hoverStroke),
  });
}
//#endregion MapTheme
//#endregion 🔖️TiledMapHost
