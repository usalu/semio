/** 🌈️ A themed scope on one element: accent, light or dark, shipped font and corner style, with an accent that stays readable.
 * @see https://www.w3.org/TR/WCAG22/#dfn-contrast-ratio */

/** 🧩️ The extension a program mounts inside a form to theme it. */
export const THEME_SCOPE_EXTENSION_ID = "ui.theme-scope";
/** ⬜️ The light and dark page backgrounds of the palette. */
export const THEME_BACKGROUNDS = { light: "#f7f3e3", dark: "#001117" } as const;
/** 📐️ WCAG 1.4.11: components and graphics need 3:1 against their background. */
export const THEME_ACCENT_CONTRAST = 3;
const STEPS = 20;
const FONTS: Readonly<Record<string, string>> = { sans: "var(--font-sans)", serif: "var(--font-serif)", mono: "var(--font-mono)" };

export type ThemeScope = Readonly<{ accent?: string; scheme?: string; font?: string; corners?: string }>;
export type ThemeAccent = Readonly<{ accent: string; foreground: string; adjusted: boolean }>;

const channels = (hex: string): number[] => [1, 3, 5].map((at) => Number.parseInt(hex.slice(at, at + 2), 16));
const luminance = (hex: string): number => {
  const [r, g, b] = channels(hex).map((channel) => (channel / 255 <= 0.04045 ? channel / 255 / 12.92 : ((channel / 255 + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
};

/** ➗️ The WCAG contrast ratio of two `#rrggbb` colours. */
export function themeContrast(left: string, right: string): number {
  const [high, low] = [luminance(left), luminance(right)].sort((a, b) => b - a);
  return (high! + 0.05) / (low! + 0.05);
}

/** 🎯️ The accent nearest to the chosen one that reaches 3:1 on `background`, with black or white text on it, whichever reads better. */
export function themeAccent(accent: string, background: string): ThemeAccent {
  const target = channels(themeContrast("#000000", background) >= themeContrast("#ffffff", background) ? "#000000" : "#ffffff");
  let chosen = accent.toLowerCase();
  for (let step = 1; step <= STEPS && themeContrast(chosen, background) < THEME_ACCENT_CONTRAST; step++) {
    chosen = `#${channels(accent).map((channel, at) => Math.floor((channel * (STEPS - step) + target[at]! * step) / STEPS + 0.5).toString(16).padStart(2, "0")).join("")}`;
  }
  const foreground = themeContrast("#000000", chosen) >= themeContrast("#ffffff", chosen) ? "#000000" : "#ffffff";
  return { accent: chosen, foreground, adjusted: chosen !== accent.toLowerCase() };
}

/** 🪞️ Puts `theme` on `element` and returns the function that takes it off again. */
export function applyThemeScope(element: HTMLElement, theme: ThemeScope): () => void {
  const properties: string[] = [];
  const attributes: string[] = [];
  const set = (name: string, value: string) => {
    element.style.setProperty(name, value);
    properties.push(name);
  };
  const mark = (name: string, value: string) => {
    element.setAttribute(name, value);
    attributes.push(name);
  };
  const forced = theme.scheme === "light" || theme.scheme === "dark";
  const addedDark = theme.scheme === "dark" && !element.classList.contains("dark");
  if (forced) {
    mark("data-ui-theme", theme.scheme!);
    if (addedDark) element.classList.add("dark");
    set("background-color", "var(--base)");
    set("color", "var(--foreground)");
  }
  if (theme.accent !== undefined && /^#[0-9a-fA-F]{6}$/.test(theme.accent)) {
    const dark = theme.scheme === "dark" || (!forced && element.closest(".dark") !== null);
    const resolved = themeAccent(theme.accent, THEME_BACKGROUNDS[dark ? "dark" : "light"]);
    for (const name of ["--color-primary", "--accent", "--active-base"]) set(name, resolved.accent);
    for (const name of ["--accent-foreground", "--active-foreground"]) set(name, resolved.foreground);
    set("--active-hover", `color-mix(in srgb, ${resolved.accent} 85%, ${resolved.foreground})`);
    set("accent-color", resolved.accent);
  }
  const font = theme.font === undefined ? undefined : FONTS[theme.font];
  if (font !== undefined) set("font-family", font);
  if (theme.corners === "rounded" || theme.corners === "round") mark("data-ui-corners", theme.corners);
  return () => {
    for (const name of properties) element.style.removeProperty(name);
    for (const name of attributes) element.removeAttribute(name);
    if (addedDark) element.classList.remove("dark");
  };
}

export type ThemePicture = Readonly<{ src: string; alt: string }>;

const picture = (chunks: unknown, alt: unknown): ThemePicture | undefined => {
  if (!Array.isArray(chunks) || !chunks.every((chunk) => typeof chunk === "string")) return undefined;
  const src = chunks.join("");
  return /^data:image\/(png|jpeg|webp|gif);base64,[A-Za-z0-9+/=]*$/.test(src) ? { src, alt: typeof alt === "string" ? alt : "" } : undefined;
};

/** 🛡️ Reads the extension props: only text choices and inline raster pictures, so nothing is fetched from elsewhere. */
export function themePictures(value: unknown): Readonly<{ theme: ThemeScope; cover?: ThemePicture; logo?: ThemePicture }> {
  const props = (value !== null && typeof value === "object" ? value : {}) as Record<string, unknown>;
  const theme = Object.fromEntries(["accent", "scheme", "font", "corners"].flatMap((key) => (typeof props[key] === "string" ? [[key, props[key]]] : []))) as ThemeScope;
  return { theme, cover: picture(props.cover, props.coverAlt), logo: picture(props.logo, props.logoAlt) };
}
