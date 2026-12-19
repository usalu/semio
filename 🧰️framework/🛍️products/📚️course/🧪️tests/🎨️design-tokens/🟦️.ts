/** 🎨️ The course design tokens: `🧬️schema/🎨️design-tokens/🔣️.json` is valid against its own schema, every contrast pair of its colour roles reaches its minimum — computed here from the values and, as the third-party oracle, by `colord`'s WCAG contrast within 0.01 —, the tokens stylesheet declares exactly the JSON's values (colour roles of both appearances, scalars, device-class overrides, conditional overrides and the forced-colours mapping, and nothing else), the device class of a window follows the JSON's widths, and a large display's root size is 16 px up to 1920 px and 20 px at 2560 px.
 *
 * @see ../../🧬️schema/🎨️design-tokens/🔣️.json
 * @see ../../🎯️targets/⚛️react/🎨️styles/🪙️tokens/🎨️.css
 * @see https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
 */

import Ajv2020 from "ajv/dist/2020";
import { colord, extend } from "colord";
import a11y from "colord/plugins/a11y";
import { describe, expect, it } from "vitest";
import { courseClassOf, COURSE_CLASSES } from "@semio-tech/course-react";
import tokenSchema from "../../🧬️schema/🎨️design-tokens/🔣️.json";
import tokensCss from "../../🎯️targets/⚛️react/🎨️styles/🪙️tokens/🎨️.css?raw";
import textCss from "../../🎯️targets/⚛️react/🎨️styles/🔤️text-and-glyphs/🎨️.css?raw";

extend([a11y]);

type Scheme = "light" | "dark";
const { default: tokens, ...schema } = tokenSchema;

function channel(value: number): number {
  const unit = value / 255;
  return unit <= 0.03928 ? unit / 12.92 : ((unit + 0.055) / 1.055) ** 2.4;
}

function luminance(hex: string): number {
  const [red, green, blue] = [1, 3, 5].map((at) => channel(Number.parseInt(hex.slice(at, at + 2), 16)));
  return 0.2126 * red! + 0.7152 * green! + 0.0722 * blue!;
}

function ratio(foreground: string, background: string): number {
  const [light, dark] = [luminance(foreground), luminance(background)].sort((a, b) => b - a);
  return (light! + 0.05) / (dark! + 0.05);
}

function colorOf(name: string, scheme: Scheme): string {
  const role = (tokens.colors as Record<string, Record<Scheme, string>>)[name];
  expect(role, name).toBeDefined();
  return role![scheme];
}

interface Declaration {
  readonly context: string;
  readonly name: string;
  readonly value: string;
}

function declared(css: string): Declaration[] {
  const text = css.replaceAll(/\/\*[\s\S]*?\*\//gu, "");
  const found: Declaration[] = [];
  const stack: string[] = [];
  let buffer = "";
  const flush = (): void => {
    const match = /^--course-([a-z0-9-]+)\s*:\s*([\s\S]+)$/u.exec(buffer.trim());
    if (match) found.push({ context: stack.join(" | "), name: match[1]!, value: match[2]!.trim().replaceAll(/\s+/gu, " ") });
    buffer = "";
  };
  for (const char of text) {
    if (char === "{") {
      stack.push(buffer.trim().replaceAll(/\s+/gu, " "));
      buffer = "";
    } else if (char === "}") {
      flush();
      stack.pop();
    } else if (char === ";") flush();
    else buffer += char;
  }
  return found;
}

function key(entry: Declaration): string {
  return `${entry.context} :: ${entry.name} :: ${entry.value}`;
}

function expectedDeclarations(): string[] {
  const rows: Declaration[] = [];
  const base = ".course-app";
  for (const [name, role] of Object.entries(tokens.colors)) {
    rows.push({ context: base, name, value: role.light });
    rows.push({ context: ".course-app.dark, .dark .course-app", name, value: role.dark });
  }
  for (const [name, value] of Object.entries(tokens.scalars)) rows.push({ context: base, name, value });
  for (const [name, classes] of Object.entries(tokens.responsive as Record<string, Record<string, string>>))
    for (const [one, value] of Object.entries(classes)) {
      const from = tokens.classes.find((entry) => entry.name === one)!.minWidth;
      rows.push({ context: `@media (min-width: ${from}px) | ${base}`, name, value });
    }
  for (const condition of tokens.conditions) rows.push({ context: `@media ${condition.media} | ${base}`, name: condition.name, value: condition.value });
  for (const [name, value] of Object.entries(tokens.forcedColors)) rows.push({ context: `@media (forced-colors: active) | ${base}`, name, value });
  return rows.map(key);
}

describe("🎨️ design tokens", () => {
  it("validates against its own schema", () => {
    const validate = new Ajv2020({ strict: false }).compile(schema);
    expect(validate(tokens), JSON.stringify(validate.errors)).toBe(true);
    expect(new Ajv2020({ strict: false }).compile(schema)({ ...tokens, colors: { ...tokens.colors, Bad_Name: { light: "#000000", dark: "#ffffff" } } })).toBe(false);
  });

  it("keeps every contrast pair above its minimum, matching the third-party computation", () => {
    expect(tokens.pairs.length).toBeGreaterThan(20);
    for (const pair of tokens.pairs)
      for (const scheme of pair.schemes as Scheme[]) {
        const [foreground, background] = [colorOf(pair.foreground, scheme), colorOf(pair.background, scheme)];
        const own = ratio(foreground, background);
        expect(own, `${scheme}: ${pair.foreground} on ${pair.background}`).toBeGreaterThanOrEqual(pair.minimum);
        expect(Math.abs(own - colord(foreground).contrast(background)), `${scheme}: ${pair.foreground} on ${pair.background}`).toBeLessThan(0.01);
      }
  });

  it("pins the ratios of the specification's table", () => {
    const table: readonly [Scheme, string, string, number][] = [
      ["light", "ink", "canvas", 17.3],
      ["light", "ink", "surface-raised", 18.4],
      ["light", "ink-2", "bar", 7.27],
      ["light", "ink-3", "bar", 4.79],
      ["light", "accent-ink", "accent-tint", 5.63],
      ["light", "on-primary", "primary", 5.36],
      ["light", "line-control", "surface-raised", 4.68],
      ["dark", "ink", "surface-raised", 15.68],
      ["dark", "accent-ink", "accent-tint", 5.61],
      ["dark", "on-primary", "primary", 5.36],
      ["light", "on-primary", "primary-hover", 6.36],
      ["dark", "on-primary", "primary-hover", 4.8],
      ["light", "on-primary", "primary-active", 7.85],
      ["dark", "on-primary", "primary-active", 4.58],
      ["dark", "focus", "primary", 3.22],
      ["dark", "line-control", "surface-raised", 3.92],
      ["dark", "danger", "surface-raised", 7.71],
    ];
    for (const [scheme, foreground, background, expected] of table) expect(ratio(colorOf(foreground, scheme), colorOf(background, scheme)), `${scheme}: ${foreground} on ${background}`).toBeCloseTo(expected, 1);
  });

  it("declares exactly the JSON's values in the tokens stylesheet", () => {
    const found = declared(tokensCss).map(key).sort();
    const expected = expectedDeclarations().sort();
    expect(found.filter((line) => !expected.includes(line))).toEqual([]);
    expect(expected.filter((line) => !found.includes(line))).toEqual([]);
    expect(found).toEqual(expected);
  });

  it("scopes every custom property to the course app and never touches the design system's palette", () => {
    for (const entry of declared(tokensCss)) expect(entry.context, entry.name).toContain(".course-app");
    expect(tokensCss.replaceAll(/\/\*[\s\S]*?\*\//gu, "")).not.toMatch(/(?:^|\s):root|--color-|--active-base|--foreground\s*:/u);
  });

  it("names the device class of a window by the JSON's widths", () => {
    expect(tokens.classes.map((entry) => entry.name)).toEqual([...COURSE_CLASSES]);
    for (const [index, entry] of tokens.classes.entries()) {
      expect(courseClassOf(entry.minWidth, 1000, false), entry.name).toBe(entry.name);
      if (index > 0) expect(courseClassOf(entry.minWidth - 1, 1000, false), `${entry.name} - 1`).toBe(tokens.classes[index - 1]!.name);
    }
    expect(courseClassOf(812, 375, true)).toBe("phone-wide");
    expect(courseClassOf(667, 375, true)).toBe("phone-wide");
    expect(courseClassOf(812, 375, false)).toBe("tablet");
    expect(courseClassOf(1366, 400, true)).toBe("laptop");
  });

  it("scales the root from 1920 px so 2560 px shows 20 px text", () => {
    const [, start, slope] = /calc\(\(16px \+ \(100vw - ([0-9]+)px\) \* ([0-9.]+)\) \* var\(--course-text-scale, 1\)\)/u.exec(textCss)?.slice(0, 3).map(Number) ?? [];
    expect(start).toBe(1920);
    expect(slope).toBeGreaterThan(0);
    const root = (width: number): number => Math.max(16, 16 + (width - start!) * slope!);
    expect(root(1920)).toBe(16);
    expect(root(1440)).toBe(16);
    expect(root(2560)).toBeCloseTo(20, 5);
    expect(root(3440)).toBeCloseTo(25.5, 5);
  });
});
