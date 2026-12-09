/** 🪟️ Oracle adapter of the window drag preview case: string-width measures the drag grip and the dimensions of the proposed tab, and the oracle compares the preview the Rust subject painted with the chip it committed, both read from the raw bytes of the subject run.
 *
 * @see ./🥒️.feature
 * @see https://github.com/sindresorhus/string-width
 */
import stringWidth from "string-width";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";

const FIXTURE = "shared://🪟️drag-preview/🔣️.json";

type Fixture = {
  readonly handle: { readonly unicode: string; readonly ascii: string; readonly paddingColumn: number };
  readonly chip: { readonly chromeCells: number; readonly height: number };
  readonly mountScope: readonly { readonly name: string; readonly matched: boolean }[];
  readonly vectors: Readonly<Record<string, readonly string[]>>;
};
type Grip = { readonly glyphs: "unicode" | "ascii"; readonly label: string; readonly grip: string };
type Drop = { readonly name: string; readonly previewRect: readonly number[]; readonly committedRect: readonly number[]; readonly previewChip: readonly string[]; readonly committedChip: readonly string[] };
type Dimensions = { readonly compact: boolean; readonly label: string };

/** 🧫️ The committed specification vectors. */
function fixture(ctx: AdapterContext): Fixture {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(FIXTURE))) as Fixture;
}

/** 🧫️ What the subject run handed over as raw bytes. */
function raw<Shape>(ctx: AdapterContext): Shape {
  return JSON.parse(new TextDecoder().decode(ctx.subjectRawBytes("rust"))) as Shape;
}

/** 📜️ The specification vector of one scenario. */
function vector(id: string) {
  return { oracle: (ctx: AdapterContext) => ({ projection: fixture(ctx).vectors[id] }) };
}

/** 📐️ Whether the chip rows fill exactly the rectangle that was committed. */
function fills(rows: readonly string[], rect: readonly number[]): boolean {
  return rows.length === rect[3] && rows.every((row) => Array.from(row).length === rect[2]);
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "window-drag-grips": {
      oracle: (ctx) => {
        const { handle } = fixture(ctx);
        return {
          projection: raw<Grip[]>(ctx).map((entry) => ({
            glyphs: entry.glyphs,
            label: entry.label,
            grip: Array.from(handle[entry.glyphs])[0],
            gripCells: stringWidth(entry.grip),
            paddingColumn: handle.paddingColumn,
            tooltip: entry.label,
            gripIsNotAControl: true,
            gripTargetsTab: true,
            closeMaximizeIndependent: true,
            dragBegins: true,
            cancelled: true,
          })),
        };
      },
    },
    "preview-matches-committed-drop": {
      oracle: (ctx) => ({
        projection: raw<Drop[]>(ctx).map((entry) => ({
          name: entry.name,
          previewShown: true,
          committedDrop: true,
          dockApplied: true,
          rectsEqual: JSON.stringify(entry.previewRect) === JSON.stringify(entry.committedRect) && fills(entry.previewChip, entry.committedRect) && fills(entry.committedChip, entry.committedRect),
          glyphsEqual: JSON.stringify(entry.previewChip) === JSON.stringify(entry.committedChip),
          strayOutside: 0,
          previewCleared: true,
          occupiedCorner: entry.name === "overflow-arrow-corner" ? true : null,
        })),
      }),
    },
    "proposed-tab-dimensions": {
      oracle: (ctx) => {
        const { chip } = fixture(ctx);
        return { projection: raw<Dimensions[]>(ctx).map((entry) => ({ compact: entry.compact, width: stringWidth(entry.label) + chip.chromeCells, height: chip.height })) };
      },
    },
    "overflow-keeps-active-chip-and-controls": vector("overflow-keeps-active-chip-and-controls"),
    "cancel-keeps-layout": vector("cancel-keeps-layout"),
    "held-preview-refreshes": vector("held-preview-refreshes"),
    "repeated-ids-scope-to-canvas": vector("repeated-ids-scope-to-canvas"),
    "removed-source-cancels-drag": vector("removed-source-cancels-drag"),
    "mount-scope-requires-live-canvas": { oracle: (ctx) => ({ projection: fixture(ctx).mountScope.map((row) => ({ name: row.name, matched: row.matched, membersAreTheCanvasWindows: true })) }) },
  },
});
