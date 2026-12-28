import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, it, expect } from "bun:test";
import { applyUiThemeToRoot, clearUiThemeFromRoot, semioTheme, clearColorResolveCache, resolveColorHex, resolveSemanticColorHex, resolveSpatialAxisColors, SPATIAL_AXIS_COLOR_REFS, resolveColorRgba, serializeCanvasThemeJson, STYLING_BOARD_PALETTES, STYLING_TOKENS, syncSessionCanvasTheme } from "../../../📦️packages/🟦️typescript/🟦️.ts";
import { paletteCss, uiCss } from "../🧰️suite-build-server/🟦️.ts";

describe("styling resolve", () => {
  it("selection fill uses accent with its paired accent-foreground so text stays readable on any theme accent", () => {
    expect(uiCss).toMatch(/::selection\s*\{\s*background-color:\s*var\(--accent\);\s*color:\s*var\(--accent-foreground\);/);
    expect(uiCss).toMatch(/::-moz-selection\s*\{\s*background-color:\s*var\(--accent\);\s*color:\s*var\(--accent-foreground\);/);
  });

  it("scoped roots resolve their own authored emphasis palette", async () => {
    const { parse } = await import("postcss");
    const rules = parse(uiCss);
    for (const appearance of ["light", "dark"]) {
      const values: string[] = [];
      rules.walkRules(rule => {
        if (rule.selector.includes(appearance === "light" ? ":root" : ".dark")) rule.walkDecls("--border-emphasized-color", declaration => { values.push(declaration.value); });
      });
      expect(values.some(value => value.includes(`--theme-${appearance}-chrome-border-emphasized`))).toBe(true);
    }
    expect(uiCss).toMatch(/:root,\s*\.dark\s*\{[^}]*--color-emphasized:\s*var\(--foreground\)/);
  });

  it("projects every level knob from levels in the token source instead of declaring it by hand", () => {
    const levels = JSON.parse(readFileSync(resolve(import.meta.dir, "../../../🔣️.json"), "utf8")).levels as Record<string, number>;
    const knobs: Record<string, string> = {
      "--level-shade-step": `${levels.shadeStepPercent}%`,
      "--element-shade-step": `${levels.elementStepPercent}%`,
      "--hover-shade-step": `${levels.hoverStepPercent}%`,
      "--glass-alpha-step": `${levels.glassAlphaStep}`,
      "--glass-blur-step": `${levels.glassBlurStepPx / 16}rem`,
      "--glass-saturate": `${levels.glassSaturate}`,
      "--veil-alpha": `${levels.veilAlpha}`,
      "--veil-blur": `${levels.veilBlurPx / 16}rem`,
      "--chip-tint": `${levels.chipTintPercent}%`,
    };
    for (const [name, value] of Object.entries(knobs)) {
      expect(paletteCss).toContain(`${name}: ${value};`);
      expect(uiCss).not.toMatch(new RegExp(`${name}\\s*:`));
    }
  });

  it("leaves panel-tab dividers to the border compositor instead of native box-shadow lines", () => {
    expect(uiCss).not.toMatch(/\[data-slot="panel-tab-button"\]:not\(:last-child\)\s*\{\s*box-shadow/);
  });

  it("leaves flowing chips borderless while the frame border owns the continuous outline", () => {
    expect(uiCss).toMatch(/\[data-window-frame-chip\]\s*\{\s*border-width:\s*0;\s*border-style:\s*none;\s*\}/);
    expect(uiCss).toMatch(
      /\[data-window-frame-chip\] > :is\([\s\S]*?\[data-slot="button-group"\][\s\S]*?\)\s*\{\s*-webkit-backdrop-filter:\s*none !important;\s*backdrop-filter:\s*none !important;\s*background-color:\s*transparent !important;/,
    );
  });

  it("keeps accessibility glass fallbacks scoped to painted regions while chip rows never paint a fill", () => {
    expect(uiCss).toMatch(
      /@supports not \(\(-webkit-backdrop-filter: blur\(1px\)\) or \(backdrop-filter: blur\(1px\)\)\) \{[\s\S]*?:is\(\.ui-glass, \.ui-veil\) \{\s*background-color: var\(--surface-bg\);/,
    );
    expect(uiCss).toMatch(
      /@media \(prefers-reduced-transparency: reduce\) \{[\s\S]*?:is\(\.ui-glass, \.ui-veil\) \{[\s\S]*?backdrop-filter: none;[\s\S]*?background-color: var\(--surface-bg\);/,
    );
    expect(uiCss).toMatch(
      /@media \(forced-colors: active\) \{[\s\S]*?:is\(\.ui-glass, \.ui-veil\) \{[\s\S]*?background-color: Canvas;\s*color: CanvasText;[\s\S]*?\[data-window-frame-border\] path \{\s*stroke: CanvasText !important;/,
    );
  });

  it("tints the hovered card with the veil so the page behind it stays the crisp surface", () => {
    expect(uiCss).toMatch(
      /\[data-layered-card\]\[data-tinted\] > \*::after \{[\s\S]*?background-color: color-mix\(in srgb, var\(--surface-bg\) calc\(var\(--veil-alpha\) \* 100%\), transparent\);/,
    );
    expect(uiCss).toMatch(
      /@media \(prefers-reduced-transparency: reduce\) \{[\s\S]*?\[data-layered-card\]\[data-tinted\] > \*::after \{\s*background-color: var\(--surface-bg\);/,
    );
    expect(uiCss).toMatch(
      /@media \(forced-colors: active\) \{[\s\S]*?\[data-layered-card\]\[data-tinted\] > \*::after \{\s*background-color: Canvas;/,
);
  });

  it("fills the frame with the content plane and keeps the chip row depth as its initial clearance", () => {
    expect(uiCss).not.toMatch(/\.window-frame-content-plane\s*\{[^}]*margin-block/);
    expect(uiCss).toMatch(
      /\.window-frame-content-plane\s*\{\s*padding-block-start: var\(--window-frame-top-clearance, 0px\);\s*padding-block-end: var\(--window-frame-bottom-clearance, 0px\);/,
    );
    expect(uiCss).toMatch(
      /\.window-frame-content-plane:has\(\s*\[data-window-content-layout="edgeless"\],\s*\[data-slot="window-dead-line-scroll"\]\s*\):not\(:has\(\[data-slot="window"\]\)\)\s*\{\s*padding-block-start: 0;\s*padding-block-end: 0;/,
    );
  });

  it("keeps scrolled-into-view rows of a panel clear of the tab strip it scrolls under", () => {
    expect(uiCss).toContain("--panel-scroll-end: var(--window-frame-bottom-clearance, 0px);");
    expect(uiCss).toContain("--panel-scroll-end: max(0px, var(--window-frame-bottom-clearance, 0px) - var(--footer-band-height));");
    expect(uiCss).toMatch(
      /\[data-slot="panel-content"\] > \[data-slot="scroll-area"\],\s*\[data-slot="panel-content"\] > \[data-slot="panel-body-stack"\] > \[data-slot="scroll-area"\]\s*\{\s*scroll-padding-block-start: var\(--window-frame-top-clearance, 0px\);\s*scroll-padding-block-end: var\(--panel-scroll-end\);/,
    );
    expect(uiCss).toMatch(
      /\[data-slot="panel-content"\] > \[data-slot="panel-body-stack"\] > \[data-slot="scroll-area"\] > \[data-slot="scroll-area-viewport"\]\s*\{\s*padding-block: var\(--window-frame-top-clearance, 0px\) var\(--panel-scroll-end\);/,
    );
  });

  it("keeps chip rows pointer-transparent and chips pointer-active, with no gap rule left", () => {
    expect(uiCss).toMatch(/:is\(\[data-slot="window-chrome-cap"\], \[data-slot="window-chrome-footer"\]\)\s*\{\s*pointer-events: none;/);
    expect(uiCss).toMatch(/\[data-window-frame-chip\]\s*\{\s*pointer-events: auto;/);
    expect(uiCss).not.toMatch(/window-frame-gap|window-chrome-gap|mode-dock-tab-gap|window-silhouette|data-window-silhouette/);
  });

  it("never lets a content plane that hosts a whole window drop its chrome clearance", () => {
    const optOut = uiCss.slice(uiCss.indexOf(".window-frame-content-plane:has("));
    const selector = optOut.slice(0, optOut.indexOf("{")).replace(/\s+/g, " ").trim();
    expect(selector).toContain(':not(:has([data-slot="window"]))');
    expect(selector.indexOf(':not(:has([data-slot="window"]))')).toBeGreaterThan(selector.indexOf('[data-slot="window-dead-line-scroll"]'));
    expect(optOut.slice(optOut.indexOf("{"), optOut.indexOf("}"))).toMatch(/padding-block-start: 0;\s*padding-block-end: 0;/);
  });

  it("resolveColorHex resolves palette var refs headlessly", () => {
    clearColorResolveCache();
    expect(resolveColorHex("var(--color-secondary)", "gray")).toBe("#34d1bf");
    expect(resolveSemanticColorHex("border-element-color", "gray")).toBe("#7b827d");
  });

  it("resolveSpatialAxisColors maps X/Y/Z to primary/secondary/tertiary permanently", () => {
    clearColorResolveCache();
    expect(resolveSpatialAxisColors()).toEqual({ x: "#ff344f", y: "#34d1bf", z: "#fa9500" });
    expect(SPATIAL_AXIS_COLOR_REFS).toEqual({ x: "var(--color-primary)", y: "var(--color-secondary)", z: "var(--color-tertiary)" });
  });

  it("resolveColorRgba returns byte tuple", () => {
    clearColorResolveCache();
    expect(resolveColorRgba("var(--color-gray)", "gray")).toEqual([123, 130, 125, 255]);
  });

  it("serializeCanvasThemeJson dark labelFill differs from light", () => {
    const light = JSON.parse(serializeCanvasThemeJson("light")) as { labelFill: readonly number[] };
    const dark = JSON.parse(serializeCanvasThemeJson("dark")) as { labelFill: readonly number[] };
    expect(light.labelFill).toEqual(STYLING_BOARD_PALETTES.light.labelFill);
    expect(dark.labelFill).toEqual(STYLING_BOARD_PALETTES.dark.labelFill);
    expect(dark.labelFill).not.toEqual(light.labelFill);
  });

  it("resolveColorHex foreground flips with html.dark appearance", () => {
    clearColorResolveCache();
    const previousDocument = globalThis.document;
    const classSet = new Set<string>();
    globalThis.document = {
      documentElement: {
        get className() {
          return [...classSet].join(" ");
        },
        set className(value: string) {
          classSet.clear();
          for (const part of value.split(/\s+/u).filter(Boolean)) classSet.add(part);
        },
        classList: {
          contains: (name: string) => classSet.has(name),
          add: (...names: string[]) => {
            for (const name of names) classSet.add(name);
          },
          remove: (...names: string[]) => {
            for (const name of names) classSet.delete(name);
          },
        },
      },
      createElement: () => {
        throw new Error("css probe unavailable in this test");
      },
    } as unknown as Document;
    try {
      document.documentElement.classList.remove("dark");
      clearColorResolveCache();
      const lightFg = resolveColorHex("var(--color-foreground)", "dark");
      document.documentElement.classList.add("dark");
      clearColorResolveCache();
      const darkFg = resolveColorHex("var(--color-foreground)", "light");
      expect(lightFg).toBe(STYLING_TOKENS.dark);
      expect(darkFg).toBe(STYLING_TOKENS.light);
      expect(darkFg).not.toBe(lightFg);
    } finally {
      globalThis.document = previousDocument;
      clearColorResolveCache();
    }
  });

  it("resolveColorHex border-emphasized flips with html.dark appearance", () => {
    clearColorResolveCache();
    const previousDocument = globalThis.document;
    const classSet = new Set<string>();
    globalThis.document = {
      documentElement: {
        classList: {
          contains: (name: string) => classSet.has(name),
          add: (...names: string[]) => {
            for (const name of names) classSet.add(name);
          },
          remove: (...names: string[]) => {
            for (const name of names) classSet.delete(name);
          },
        },
      },
      createElement: () => {
        throw new Error("css probe unavailable in this test");
      },
    } as unknown as Document;
    try {
      document.documentElement.classList.remove("dark");
      clearColorResolveCache();
      const lightEmphasis = resolveColorHex("var(--border-emphasized-color)", "gray");
      document.documentElement.classList.add("dark");
      clearColorResolveCache();
      const darkEmphasis = resolveColorHex("var(--border-emphasized-color)", "gray");
      expect(lightEmphasis).toBe(STYLING_TOKENS.dark);
      expect(darkEmphasis).toBe(STYLING_TOKENS.light);
      expect(darkEmphasis).not.toBe(lightEmphasis);
    } finally {
      globalThis.document = previousDocument;
      clearColorResolveCache();
    }
  });

  it("keeps WASM session palettes independent for two drafts with the same theme id", () => {
    const makeRoot = (dark: boolean) => ({
      classList: { contains: (name: string) => dark && name === "dark" },
      dataset: {},
      style: { setProperty() {}, removeProperty() {} },
    }) as unknown as HTMLElement;
    const left = makeRoot(false), right = makeRoot(true);
    const draft = (hex: string) => {
      const theme = semioTheme();
      const light = theme.appearances.light;
      return { ...theme, appearances: { ...theme.appearances, light: { ...light, board: { ...light.board, labelFill: { hex } } } } };
    };
    const label = (root: HTMLElement) => {
      let result: number[] = [];
      syncSessionCanvasTheme({ setCanvasThemeJson(json) { result = JSON.parse(json).labelFill; } }, root);
      return result;
    };
    try {
      applyUiThemeToRoot(left, draft("#17b189"));
      applyUiThemeToRoot(right, draft("#138acf"));
      expect(label(left)).toEqual([23, 177, 137, 255]);
      expect(label(right)).toEqual(STYLING_BOARD_PALETTES.dark.labelFill);
      applyUiThemeToRoot(left, draft("#da6853"));
      expect(label(left)).toEqual([218, 104, 83, 255]);
      clearUiThemeFromRoot(left);
      expect(label(left)).toEqual(STYLING_BOARD_PALETTES.light.labelFill);
      expect(label(right)).toEqual(STYLING_BOARD_PALETTES.dark.labelFill);
    } finally {
      clearUiThemeFromRoot(left);
      clearUiThemeFromRoot(right);
    }
  });

  it("syncSessionCanvasTheme pushes serialized palette into a session", () => {
    const calls: string[] = [];
    syncSessionCanvasTheme({
      setCanvasThemeJson(json: string) {
        calls.push(json);
      },
    });
    expect(calls).toHaveLength(1);
    const parsed = JSON.parse(calls[0]!) as { labelFill: readonly number[] };
    expect(parsed.labelFill).toEqual(STYLING_BOARD_PALETTES.light.labelFill);
  });
});
