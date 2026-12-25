/** 🧪️ Theme scopes against shared fixtures, with colord as the independent contrast oracle. */
import { describe, expect, test } from "bun:test";
import { colord, extend } from "colord";
import a11y from "colord/plugins/a11y";
import { THEME_ACCENT_CONTRAST, applyThemeScope, themeAccent, themePictures } from "../🌈️scope/🟦️.ts";
import cases from "../🧫️fixtures/🔣️.json";

extend([a11y]);

describe("theme accent", () => {
  for (const entry of cases) {
    test(entry.name, () => {
      const resolved = themeAccent(entry.input, entry.background);
      expect(resolved).toEqual(entry.expect);
      expect(colord(resolved.accent).contrast(entry.background)).toBeGreaterThanOrEqual(THEME_ACCENT_CONTRAST - 0.05);
      expect(colord(resolved.accent).contrast(resolved.foreground)).toBeGreaterThanOrEqual(4.5);
    });
  }
});

describe("theme scope", () => {
  test("is put on and taken off completely", () => {
    const form = document.createElement("div");
    const remove = applyThemeScope(form, { accent: "#0a7d5c", scheme: "dark", font: "serif", corners: "round" });
    expect([form.getAttribute("data-ui-theme"), form.getAttribute("data-ui-corners"), form.classList.contains("dark")]).toEqual(["dark", "round", true]);
    expect(form.style.getPropertyValue("--accent")).toBe(themeAccent("#0a7d5c", "#001117").accent);
    expect(form.style.getPropertyValue("font-family")).toBe("var(--font-serif)");
    remove();
    expect([form.getAttribute("data-ui-theme"), form.getAttribute("data-ui-corners"), form.classList.contains("dark"), form.style.length]).toEqual([null, null, false, 0]);
  });

  test("automatic keeps the app's appearance and unknown values are ignored", () => {
    const form = document.createElement("div");
    applyThemeScope(form, { scheme: "auto", font: "comic", corners: "sharp", accent: "red" });
    expect(form.getAttribute("data-ui-theme")).toBeNull();
    expect(form.style.length).toBe(0);
  });

  test("only inline raster pictures are shown", () => {
    const inline = "data:image/png;base64,iVBORw0KGgo=";
    expect(themePictures({ accent: "#000000", logo: [inline.slice(0, 10), inline.slice(10)], logoAlt: "Logo", cover: ["https://tracker.test/a.png"] })).toEqual({ theme: { accent: "#000000" }, logo: { src: inline, alt: "Logo" }, cover: undefined });
    expect(themePictures({ logo: ["data:image/svg+xml;base64,AA=="] }).logo).toBeUndefined();
  });
});
