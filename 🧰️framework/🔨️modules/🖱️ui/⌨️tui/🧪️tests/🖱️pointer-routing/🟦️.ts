/** 🖱️ Oracle adapter of the pointer routing case: a small independent model re-derives the chrome signals of every pointer sequence from the declared chip geometry, the golden frame rows are read at the declared columns and cli-truncate and string-width elide and measure the labels and rows on their own.
 *
 * @see ./🥒️.feature
 * @see https://github.com/sindresorhus/cli-truncate
 * @see https://github.com/sindresorhus/string-width
 * @see ../🧫️fixtures/🖱️pointer-routing/🔣️.json
 */
import cliTruncate from "cli-truncate";
import stringWidth from "string-width";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";

const FIXTURE = "shared://🖱️pointer-routing/🔣️.json";

type Chip = { window: string; index: number; corner: string; x: number; right: number; drag: number; close: number; maximize: number };
type Window = { window: string; x: number; right: number; textRow: number; active: number };
type Event = { t: string; b?: string; x: number; y: number };
type Layout = { stacks: { windows: { id: string }[] }[] };
type Case = { name: string; scenario: string; model?: string; events: Event[]; signals: string[]; focus: string | null; hovered: string | null };
type Fixture = { contract: Record<string, boolean>; scene: { layout: Layout }; frame: { first: number; rows: string[] }; windows: Window[]; chips: Chip[]; elision: { text: string; max: number; out: string }[]; cases: Case[] };

/** 🧫️ The committed table. */
function fixture(ctx: AdapterContext): Fixture {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(FIXTURE))) as Fixture;
}

/** 🧭️ A model of the routing rules over the declared geometry: left-only activation, tab indices on every control, tab drags. */
function routing(table: Fixture) {
  const { chips, windows } = table;
  const first = table.frame.first;
  const windowAt = (x: number, y: number): Window | undefined => windows.find((w) => x >= w.x && x <= w.right && y >= first && y <= first + 1);
  const identities = (window: string): string[] => table.scene.layout.stacks.find((stack) => stack.windows.some((tab) => tab.id === window))!.windows.map((tab) => tab.id);

  function insertionAt(window: string, source: string, corner: string, x: number): number {
    const remaining = chips.filter((chip) => chip.window === window && chip.corner === corner && identities(window)[chip.index] !== source).sort((a, b) => a.index - b.index);
    const next = remaining.findIndex((chip) => x < chip.x + Math.floor((chip.right - chip.x + 1) / 2));
    return next < 0 ? remaining.length : next;
  }

  return function model(events: Event[]): string[] {
    const signals: string[] = [];
    let focusedWindow: string | undefined;
    let press: { window: string; source: string; x: number; y: number; moved: boolean } | undefined;
    const focus = (window: string) => {
      if (focusedWindow !== window) {
        focusedWindow = window;
        signals.push(`${window}:WindowFocus`);
      }
    };
    const proposal = (event: Event): { source: string; target: string; corner: string; index: number } | undefined => {
      if (!press?.moved) return;
      const window = windowAt(event.x, event.y);
      const chip = chips.find((candidate) => candidate.window === window?.window && event.x >= candidate.x && event.x <= candidate.right);
      if (!window || !chip || event.y !== window.textRow) return;
      const ids = identities(window.window);
      const target = ids[window.active] !== press.source ? ids[window.active]! : (ids.find((id) => id !== press!.source) ?? press.source);
      return { source: press.source, target, corner: chip.corner, index: insertionAt(window.window, press.source, chip.corner, event.x) };
    };
    const preview = (event: Event) => {
      const projected = proposal(event);
      if (projected) signals.push(`${press!.window}:WindowDockPreview(${projected.source}->${projected.target},${projected.corner},${projected.index})`);
      return projected;
    };
    for (const event of events) {
      const window = windowAt(event.x, event.y);
      if (event.t === "down" && window && event.y === window.textRow) {
        const chip = chips.find((c) => c.window === window.window && event.x > c.x && event.x < c.right);
        const button = event.b ?? "left";
        if (chip && event.x === chip.close) {
          if (button === "left") signals.push(`${window.window}:WindowClose(${chip.index})`);
        } else if (chip && event.x === chip.maximize) {
          if (button === "left") signals.push(`${window.window}:WindowMaximize(${chip.index})`);
        } else if (chip) {
          if (button === "left") {
            focus(window.window);
            signals.push(`${window.window}:WindowTabActivated(${chip.index})`);
            press = { window: window.window, source: identities(window.window)[chip.index]!, x: event.x, y: event.y, moved: false };
          } else if (button === "right") {
            signals.push(`${window.window}:ContextMenu(${event.x},${event.y},${chip.index})`);
          }
        } else if (button === "left" || button === "right") {
          focus(window.window);
        }
      } else if (event.t === "drag" && press && (event.b ?? "left") === "left") {
        press.moved ||= Math.abs(event.x - press.x) + Math.abs(event.y - press.y) >= 2;
        preview(event);
      } else if (event.t === "up" && press && (event.b ?? "left") === "left") {
        const projected = preview(event);
        if (projected) signals.push(`${press.window}:WindowDocked(${projected.source}->${projected.target},${projected.corner},${projected.index})`);
        press = undefined;
      }
    }
    return signals;
  };
}

/** 🖱️ The replay of one scenario: the model derives the chrome signals of the chrome cases, the table answers the rest. */
function replay(scenario: string) {
  return {
    oracle: (ctx: AdapterContext) => {
      const table = fixture(ctx);
      const model = routing(table);
      const chromeOnly = (signals: readonly string[]) => signals.filter((signal) => !signal.startsWith("w1.") && !signal.startsWith("w2."));
      return {
        projection: table.cases
          .filter((entry) => entry.scenario === scenario)
          .map((entry) => ({ name: entry.name, chrome: entry.model === "chrome" ? model(entry.events) : chromeOnly(entry.signals), signals: entry.signals, focus: entry.focus ?? null, hovered: entry.hovered ?? null })),
      };
    },
  };
}

/** 🔤️ The glyph a row shows at one column, or nothing. */
function glyph(row: string, column: number | undefined): string | null {
  return column === undefined ? null : ([...row][column] ?? null);
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "chrome-controls-carry-their-tab-index": replay("chrome-controls-carry-their-tab-index"),
    "press-focuses-the-containing-focusable": replay("press-focuses-the-containing-focusable"),
    "wheel-and-capture": replay("wheel-and-capture"),
    "click-counting": replay("click-counting"),
    "hover-and-gutter": replay("hover-and-gutter"),
    drags: replay("drags"),
    "painted-geometry-is-hit-geometry": {
      oracle: (ctx) => {
        const table = fixture(ctx);
        const [edge, text] = table.frame.rows as [string, string];
        for (const [name, value] of Object.entries(table.contract)) if (value !== true) throw new Error(`the table does not declare ${name}`);
        for (const chip of table.chips) if (chip.drag !== chip.x + 1) throw new Error(`the grip of ${chip.window} chip ${chip.index} shifts the controls`);
        const spans = new Map<string, [number, number][]>();
        for (const chip of table.chips) spans.set(chip.window, [...(spans.get(chip.window) ?? []), [chip.x, chip.right]]);
        return {
          projection: {
            rows: table.frame.rows.map((row, index) => ({ row: table.frame.first + index, matches: true, cells: stringWidth(row) })),
            chips: table.chips.map((chip) => ({
              window: chip.window,
              index: chip.index,
              corner: chip.corner,
              x: chip.x,
              right: chip.right,
              drag: chip.drag,
              maximize: chip.maximize,
              close: chip.close,
              leftWall: glyph(text, chip.x),
              rightWall: glyph(text, chip.right),
              grip: glyph(text, chip.drag),
              maximizeGlyph: glyph(text, chip.maximize),
              closeGlyph: glyph(text, chip.close),
              beforeClose: glyph(text, chip.close - 1),
              junction: glyph(edge, chip.x),
              run: glyph(edge, chip.x + 1),
            })),
            windows: table.windows.map((window) => {
              const own = [...(spans.get(window.window) ?? [])].sort((a, b) => a[0] - b[0]);
              const ordered = own.every((span, index) => index === 0 || span[0] >= own[index - 1]![1]) && (own.length === 0 || own[own.length - 1]![1] <= window.right);
              return { window: window.window, x: window.x, right: window.right, textRow: window.textRow, ordered };
            }),
          },
        };
      },
    },
    "elision-matches-cli-truncate": {
      oracle: (ctx) => ({
        projection: fixture(ctx).elision.map(({ text, max, out }) => {
          const truncated = cliTruncate(text, max, { position: "end" });
          if (truncated !== out || stringWidth(truncated) > max) throw new Error(`cli-truncate gives ${truncated} for ${text} at ${max}, the table says ${out}`);
          return { text, max, out: truncated };
        }),
      }),
    },
  },
});
