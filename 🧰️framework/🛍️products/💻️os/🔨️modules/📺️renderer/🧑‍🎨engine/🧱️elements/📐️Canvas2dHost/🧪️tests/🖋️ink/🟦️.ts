/** 🖋️ Canvas inks stay readable in every theme and appearance, and the painter resolves them against the active palette. */
import { expect, it, vi } from "vitest";
import Ajv from "ajv";
import { colord, extend } from "colord";
import a11yPlugin from "colord/plugins/a11y";
import { parseUiTheme, semioTheme, type Rgba8 } from "@semio-tech/ui-styling";
import { canvasInkCss, legibleInk, readCanvasInkPalette, type CanvasInkRole } from "../../🖋️ink/🟦️.ts";
import { drawSceneNode } from "../../🎨️paint/🟦️.ts";
import fixture from "../🧫️fixtures/🖋️ink/🔣️.json";
import monoTheme from "../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🌓️theme/🔣️.json";
import gumballSchema from "../../🧬️schema/🔣️gumball-meta/🔣️.json";
import layersSchema from "../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🧱️canvas2d-layers/🧬️.json";

extend([a11yPlugin]);

const ROLES: readonly CanvasInkRole[] = ["foreground", "muted", "accent", "info", "success", "warning", "danger"];
const APPEARANCES = ["light", "dark"] as const;
const rgba = ([r, g, b]: readonly number[]): Rgba8 => [r!, g!, b!, 255];
const oracle = (ink: readonly number[], surface: readonly number[]) => colord({ r: ink[0]!, g: ink[1]!, b: ink[2]! }).contrast({ r: surface[0]!, g: surface[1]!, b: surface[2]! });

for (const example of fixture.legible) it(`resolves: ${example.name}`, () => {
  const resolved = legibleInk(rgba(example.ink), rgba(example.surface));
  expect(resolved.slice(0, 3)).toEqual(example.expected);
  expect(oracle(resolved, example.surface)).toBeGreaterThanOrEqual(4.49);
});

it("keeps every role readable in the premade themes, light and dark", () => {
  for (const theme of [semioTheme(), parseUiTheme(monoTheme)]) for (const appearance of APPEARANCES) {
    const palette = readCanvasInkPalette(theme, appearance);
    for (const role of ROLES) expect(oracle(palette[role], palette.surface), `${theme.id} ${appearance} ${role}`).toBeGreaterThanOrEqual(4.49);
  }
});

it("keeps every role readable on custom theme surfaces", () => {
  for (const surface of fixture.customSurfaces) {
    const theme = structuredClone(semioTheme()) as unknown as { colors: Record<string, string>; appearances: Record<string, { board: Record<string, unknown> }> };
    theme.colors["ink-test-surface"] = colord({ r: surface[0]!, g: surface[1]!, b: surface[2]! }).toHex();
    for (const appearance of APPEARANCES) {
      theme.appearances[appearance]!.board.rasterClear = { token: "ink-test-surface" };
      const palette = readCanvasInkPalette(structuredClone(theme) as unknown as ReturnType<typeof semioTheme>, appearance);
      for (const role of ROLES) expect(oracle(palette[role], surface), `${appearance} ${role} on ${surface}`).toBeGreaterThanOrEqual(4.49);
    }
  }
});

it("admits inks in the canvas layer schema", () => {
  const validate = new Ajv({ strict: false }).addSchema(gumballSchema).compile(layersSchema);
  for (const record of fixture.records.valid) expect(validate(record), JSON.stringify(record)).toBe(true);
  for (const record of fixture.records.invalid) expect(validate(record), JSON.stringify(record)).toBe(false);
});

it("paints a record's ink with the active palette and its alpha", () => {
  const host = globalThis as { Path2D?: unknown };
  const original = host.Path2D;
  host.Path2D = class { constructor(readonly svg?: string) {} };
  const ctx = { save: vi.fn(), restore: vi.fn(), fill: vi.fn(), stroke: vi.fn(), setLineDash: vi.fn(), fillStyle: "", strokeStyle: "" };
  const palette = readCanvasInkPalette(semioTheme(), "dark");
  const segments = [{ kind: "move", to: [0, 0] }, { kind: "line", to: [1, 0] }] as const;
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D, { segments, fill: { kind: "solid", ink: { role: "accent", alpha: 0.35 } }, stroke: { ink: { role: "foreground" }, width: 1 } }, new Map(), 1, undefined, palette);
  expect(ctx.fillStyle).toBe(canvasInkCss(palette, { role: "accent", alpha: 0.35 }));
  expect(ctx.strokeStyle).toBe(canvasInkCss(palette, { role: "foreground" }));
  expect(() => drawSceneNode(ctx as unknown as CanvasRenderingContext2D, { segments, stroke: { ink: { role: "muted" } } }, new Map())).toThrow("ink palette");
  host.Path2D = original;
});
