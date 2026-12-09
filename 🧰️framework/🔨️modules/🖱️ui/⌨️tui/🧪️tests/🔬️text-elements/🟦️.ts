/** 🔬️ Oracle adapter of the text and list elements case: Intl.Segmenter cuts the clusters the caret crosses, d3-hierarchy derives the ancestors of a tree filter match and string-width measures the cells of every painted row, all read from the raw bytes of the subject run.
 *
 * @see ./🥒️.feature
 * @see https://github.com/d3/d3-hierarchy
 * @see https://github.com/sindresorhus/string-width
 * @see https://tc39.es/ecma402/#segmenter-objects
 */
import { type HierarchyNode, stratify } from "d3-hierarchy";
import stringWidth from "string-width";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";

const FIXTURE = "shared://🔬️text-elements/🔣️.json";
const ROOT = "\u0000root";

type Item = { readonly id: string; readonly label: string; readonly depth: number };
type Mode = "cluster" | "scalar";
type Fixture = { readonly vectors: Readonly<Record<string, readonly string[]>> };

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

/** ✂️ The extended grapheme clusters of a text. */
function clusters(value: string): string[] {
  return Array.from(new Intl.Segmenter("und", { granularity: "grapheme" }).segment(value), (part) => part.segment);
}

/** 📏️ The cells of a text: the whole string in cluster mode, one scalar at a time in scalar mode. */
function cells(value: string, mode: Mode): number {
  return mode === "cluster" ? stringWidth(value) : Array.from(value).reduce((total, scalar) => total + stringWidth(scalar), 0);
}

/** 🔎️ Whether a lowercase text contains every lowercase token of a query. */
function contains(value: string, tokens: readonly string[]): boolean {
  const lowered = value.toLowerCase();
  return tokens.every((token) => lowered.includes(token));
}

/** 🔤️ The lowercase tokens of a query. */
function tokensOf(query: string): string[] {
  return query.toLowerCase().split(/\s+/u).filter((token) => token.length > 0);
}

type Row = { readonly id: string; readonly parent: string | null; readonly label: string; readonly index: number };

/** 🌳️ The forest of pre-ordered items as one d3 hierarchy under a virtual root. */
function hierarchy(items: readonly Item[]): HierarchyNode<Row> {
  const rows: Row[] = [{ id: ROOT, parent: null, label: "", index: -1 }];
  const stack: string[] = [];
  items.forEach((item, index) => {
    rows.push({ id: item.id, parent: item.depth === 0 ? ROOT : stack[item.depth - 1]!, label: item.label, index });
    stack[item.depth] = item.id;
  });
  return stratify<Row>().id((row) => row.id).parentId((row) => row.parent)(rows);
}

/** 🌳️ The items a filter keeps — every match and the ancestors of every match — and the first item that matches itself. */
function filtered(items: readonly Item[], query: string): { visible: string[]; selected: number | null } {
  const tokens = tokensOf(query);
  const root = hierarchy(items);
  const matches = new Set<number>();
  const kept = new Set<number>();
  for (const node of root.descendants()) {
    if (node.parent === null) continue;
    const path = node
      .ancestors()
      .reverse()
      .slice(1)
      .map((step) => step.data.label)
      .join("/");
    if (contains(path, tokens)) {
      matches.add(node.data.index);
      for (const step of node.ancestors()) if (step.parent !== null) kept.add(step.data.index);
    }
  }
  return { visible: items.filter((_, index) => kept.has(index)).map((item) => item.id), selected: items.findIndex((_, index) => matches.has(index)) >= 0 ? items.findIndex((_, index) => matches.has(index)) : null };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "press-selects-double-press-activates": vector("press-selects-double-press-activates"),
    "list-keys-wheel-hover-and-scroll-bar": vector("list-keys-wheel-hover-and-scroll-bar"),
    "list-toggle-empty-and-status": vector("list-toggle-empty-and-status"),
    "wizard-signals-carry-option-identities": vector("wizard-signals-carry-option-identities"),
    "held-backspace-stays": vector("held-backspace-stays"),
    "wizard-paste-and-refresh": vector("wizard-paste-and-refresh"),
    "wizard-filters-fifty-thousand": {
      oracle: (ctx) => {
        const { options, query } = raw<{ options: string[]; query: string }>(ctx);
        const tokens = tokensOf(query);
        return { projection: { count: options.filter((option) => contains(option, tokens)).length, withinBudget: true } };
      },
    },
    "table-survives-stale-selection": vector("table-survives-stale-selection"),
    "table-rule-reaches-scroll-track": vector("table-rule-reaches-scroll-track"),
    "divider-joins-walls": vector("divider-joins-walls"),
    "log-scrolls-by-wheel-and-keys": vector("log-scrolls-by-wheel-and-keys"),
    "caret-crosses-whole-clusters": {
      oracle: (ctx) =>
        ({
          projection: raw<{ samples: string[] }>(ctx).samples.map((sample) => {
            const parts = clusters(sample);
            const without = (index: number) => parts.filter((_, at) => at !== index).join("");
            return {
              text: sample,
              left: parts.map((_, at) => parts.slice(0, parts.length - 1 - at).join("")),
              right: parts.map((_, at) => parts.slice(0, at + 1).join("")),
              backspaced: without(Math.min(2, parts.length) - 1),
              deleted: without(1),
            };
          }),
        }),
    },
    "caret-repairs-inside-a-character": vector("caret-repairs-inside-a-character"),
    "input-ignores-control-and-edits-words": vector("input-ignores-control-and-edits-words"),
    "input-scrolls-and-click-places-caret": vector("input-scrolls-and-click-places-caret"),
    "select-cycles-by-key-wheel-and-click": vector("select-cycles-by-key-wheel-and-click"),
    "tree-expands-and-walks": vector("tree-expands-and-walks"),
    "tree-filter-keeps-ancestors": {
      oracle: (ctx) => {
        const { items, queries } = raw<{ items: Item[]; queries: string[] }>(ctx);
        return { projection: queries.map((query) => ({ query, ...filtered(items, query) })) };
      },
    },
    "tree-clearing-filter-keeps-selection": vector("tree-clearing-filter-keeps-selection"),
    "tree-pointer-toggles-selects-activates": vector("tree-pointer-toggles-selects-activates"),
    "tree-filters-fifty-thousand": {
      oracle: (ctx) => {
        const { items, query } = raw<{ items: Item[]; query: string }>(ctx);
        const { visible } = filtered(items, query);
        return { projection: { count: visible.length, first: visible.slice(0, 3), withinBudget: true } };
      },
    },
    "scrollable-scrolls-both-axes": vector("scrollable-scrolls-both-axes"),
    "scrollable-keeps-wide-clusters-whole": vector("scrollable-keeps-wide-clusters-whole"),
    "progress-animates-only-when-unknown": vector("progress-animates-only-when-unknown"),
    "toggle-flips-and-reports-hover": vector("toggle-flips-and-reports-hover"),
    "width-mode-carets": {
      oracle: (ctx) => ({
        projection: raw<{ mode: Mode; text: string; row: string }[]>(ctx).map((entry) => ({
          mode: entry.mode,
          inputColumn: cells(entry.text, entry.mode),
          paintedWidth: cells(entry.row, entry.mode),
          clickBeforeLast: true,
          treeColumn: 2 + cells(entry.text, entry.mode),
          wizardColumn: 2 + cells(entry.text, entry.mode),
        })),
      }),
    },
    "width-mode-elision": {
      oracle: (ctx) => ({
        projection: raw<{ widget: string; mode: Mode; rows: string[]; width: number }[]>(ctx).map((entry) => ({ widget: entry.widget, mode: entry.mode, rowsFit: entry.rows.every((row) => cells(row, entry.mode) <= entry.width), edgeClean: true })),
      }),
    },
  },
});
