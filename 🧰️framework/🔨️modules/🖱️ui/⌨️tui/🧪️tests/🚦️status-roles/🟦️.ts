/** 🚦️ Oracle adapter of the status roles case: colord measures the WCAG contrast of every colour pair the Rust theme draws and string-width measures every glyph, both read from the raw bytes of the subject run.
 *
 * @see ./🥒️.feature
 * @see https://github.com/omgovich/colord
 * @see https://github.com/sindresorhus/string-width
 */
import { colord, extend } from "colord";
import a11yPlugin from "colord/plugins/a11y";
import stringWidth from "string-width";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";

extend([a11yPlugin]);

const FIXTURE = "shared://🚦️status-roles/🔣️.json";

type Pair = { readonly id: string; readonly fg: readonly [number, number, number]; readonly bg: readonly [number, number, number]; readonly minimum: number };
type Spinner = { readonly unicode: readonly string[]; readonly ascii: readonly string[]; readonly still: string };
type Mapping = { readonly status: string; readonly role: string; readonly glyph: string };
type Fixture = { readonly spinner: Spinner; readonly mapping: readonly Mapping[]; readonly appearance: unknown };

/** 🧫️ What the subject run handed over as raw bytes. */
function raw<Row>(ctx: AdapterContext): Row[] {
  return JSON.parse(new TextDecoder().decode(ctx.subjectRawBytes("rust"))) as Row[];
}

/** 🧫️ The committed specification vectors. */
function vectors(ctx: AdapterContext): Fixture {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(FIXTURE))) as Fixture;
}

/** 🔆️ A ratio or luminance rounded to hundredths. */
function round(value: number): number {
  return Math.round(value * 100) / 100;
}

/** 🎨️ One colour triple as colord reads it. */
function colour(channels: readonly [number, number, number]) {
  return colord({ r: channels[0], g: channels[1], b: channels[2] });
}

/** 🔆️ The WCAG contrast of every raw pair as colord measures it. */
function measured(ctx: AdapterContext): unknown[] {
  return raw<Pair>(ctx).map((pair) => {
    const ratio = round(colour(pair.fg).contrast(colour(pair.bg)));
    return { id: pair.id, fg: pair.fg, bg: pair.bg, ratio, meets: ratio >= pair.minimum };
  });
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "status-contrast": { oracle: (ctx) => ({ projection: measured(ctx) }) },
    "status-roles-distinct": {
      oracle: (ctx) => ({
        projection: raw<{ appearance: string; colours: readonly (readonly [number, number, number])[] }>(ctx).map((row) => ({
          appearance: row.appearance,
          distinct: row.colours.every((found, index) => row.colours.slice(index + 1).every((other) => colour(found).toHex() !== colour(other).toHex())),
        })),
      }),
    },
    "reference-contrast": {
      oracle: (ctx) => ({ projection: { pairs: measured(ctx), luminance: { white: round(colord("#ffffff").luminance()), black: round(colord("#000000").luminance()) } } }),
    },
    "text-contrast": { oracle: (ctx) => ({ projection: measured(ctx) }) },
    "glyph-cells": {
      oracle: (ctx) => ({ projection: raw<{ id: string; glyph: string }>(ctx).map((row) => ({ id: row.id, glyph: row.glyph, cells: stringWidth(row.glyph), printable: /^[ -~]*$/u.test(row.glyph) })) }),
    },
    "running-spinner": {
      oracle: (ctx) => {
        const { spinner, mapping } = vectors(ctx);
        const ticks = Array.from({ length: 8 }, (_, tick) => tick);
        const success = mapping.find((row) => row.status === spinner.still)?.glyph ?? "";
        return { projection: { unicode: ticks.map((tick) => spinner.unicode[tick % 4]), ascii: ticks.map((tick) => spinner.ascii[tick % 4]), still: ticks.map(() => success) } };
      },
    },
    "status-table": { oracle: (ctx) => ({ projection: vectors(ctx).mapping }) },
    "appearance-switch": { oracle: (ctx) => ({ projection: vectors(ctx).appearance }) },
  },
});
