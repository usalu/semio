/** 📜️ Oracle adapter of the rows case: fast-check runs the laws of the filter and a plain lowercase token scan answers every query the Rust subject was asked, read from the raw bytes of the subject run.
 *
 * @see ./🥒️.feature
 * @see https://fast-check.dev
 */
import fc from "fast-check";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";

const FIXTURE = "shared://📜️rows/🔣️.json";

type Generator = { readonly verbs: readonly string[]; readonly owners: readonly string[]; readonly projects: number; readonly targets: number; readonly ownerEvery: number };
type Fixture = {
  readonly generator: Generator;
  readonly random: { readonly labels: number; readonly words: readonly string[] };
  readonly typing: { readonly rows: number; readonly historyWindow: number; readonly filtered: { readonly query: string } };
  readonly vectors: Readonly<Record<string, readonly string[]>>;
};

/** 🧫️ The committed specification vectors and generators. */
function fixture(ctx: AdapterContext): Fixture {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(FIXTURE))) as Fixture;
}

/** 🧫️ What the subject run handed over as raw bytes. */
function raw<Shape>(ctx: AdapterContext): Shape {
  return JSON.parse(new TextDecoder().decode(ctx.subjectRawBytes("rust"))) as Shape;
}

/** 🏭️ The generated row labels of the fixture. */
function labels(generator: Generator, count: number): string[] {
  return Array.from({ length: count }, (_, n) => `${generator.verbs[n % generator.verbs.length]} / ${generator.owners[Math.floor(n / generator.ownerEvery) % generator.owners.length]} / project${n % generator.projects} / target${n % generator.targets}`);
}

/** 🔎️ The rows whose lowercase label contains every lowercase token of the query, in row order. */
function rowsOf(all: readonly string[], query: string): number[] {
  const tokens = query.toLowerCase().split(/\s+/u).filter((token) => token.length > 0);
  const lowered = all.map((label) => label.toLowerCase());
  return lowered.flatMap((label, row) => (tokens.every((token) => label.includes(token)) ? [row] : []));
}

/** 📋️ The count, bounds and sum of a row list. */
function summary(query: string, rows: readonly number[]) {
  return { query, count: rows.length, first: rows[0] ?? null, last: rows[rows.length - 1] ?? null, sum: rows.reduce((total, row) => total + row, 0) };
}

/** ⚖️ Whether a fast-check property holds for every run. */
function holds(property: fc.IPropertyWithHooks<[string, string]>): boolean {
  try {
    fc.assert(property, { numRuns: 200, seed: 42 });
    return true;
  } catch {
    return false;
  }
}

/** 📜️ The specification vector of one scenario. */
function vector(id: string) {
  return { oracle: (ctx: AdapterContext) => ({ projection: fixture(ctx).vectors[id] }) };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "query-selects-rows": {
      oracle: (ctx) => {
        const { fixed, queries, generated, labels: all } = raw<{ fixed: string[]; queries: string[]; generated: string[]; labels: string[] }>(ctx);
        const answers = queries.map((query) => summary(query, rowsOf(fixed, query)));
        return { projection: { index: answers, listModel: answers, random: generated.map((query) => summary(query, rowsOf(all, query))) } };
      },
    },
    "filter-laws": {
      oracle: (ctx) => {
        const { generator, random } = fixture(ctx);
        const all = labels(generator, random.labels);
        const words = fc.constantFrom(...random.words);
        const law = (check: (first: string, second: string) => boolean) => holds(fc.property(words, words, check));
        const same = (left: readonly number[], right: readonly number[]) => left.length === right.length && left.every((row, index) => row === right[index]);
        return {
          projection: {
            ascending: law((first, second) => rowsOf(all, `${first} ${second}`).every((row, index, rows) => index === 0 || rows[index - 1]! < row)),
            tokenOrderIrrelevant: law((first, second) => same(rowsOf(all, `${first} ${second}`), rowsOf(all, `${second} ${first}`))),
            repeatedTokenIrrelevant: law((first, second) => same(rowsOf(all, `${first} ${second}`), rowsOf(all, `${first} ${first} ${second}`))),
            conjunction: law((first, second) => same(rowsOf(all, `${first} ${second}`), rowsOf(all, first).filter((row) => rowsOf(all, second).includes(row)))),
          },
        };
      },
    },
    "typing-scans-previous": {
      oracle: (ctx) => {
        const { typing, generator } = fixture(ctx);
        const { queries, costs, repeat } = raw<{ queries: string[]; costs: number[]; repeat: number }>(ctx);
        const all = labels(generator, typing.rows);
        let previous = all.length;
        const keystrokes = queries.map((query, index) => {
          const found = rowsOf(all, query).length;
          const row = { query, rows: found, withinPrevious: costs[index]! <= previous };
          previous = Math.max(found, 1);
          return row;
        });
        return { projection: { keystrokes, repeatCostsNothing: repeat === 0 } };
      },
    },
    "backspace-uses-history": {
      oracle: (ctx) => {
        const { typing, generator } = fixture(ctx);
        const { long, historyWindow } = raw<{ long: string; historyWindow: number }>(ctx);
        const all = labels(generator, typing.rows);
        const prefixes = Array.from({ length: [...long].length }, (_, count) => [...long].slice(0, count + 1).join(""));
        const answer = (query: string) => summary(query, rowsOf(all, query));
        const backwards = [...prefixes].reverse();
        return {
          projection: {
            typed: prefixes.map(answer),
            recent: backwards.slice(1, 1 + historyWindow).map(answer),
            recentCostsNothing: true,
            older: backwards.slice(historyWindow + 1).map(answer),
          },
        };
      },
    },
    "keystrokes-stay-fast": {
      oracle: (ctx) => {
        const { typing, generator } = fixture(ctx);
        const all = labels(generator, typing.rows);
        const { queries } = raw<{ queries: string[] }>(ctx);
        return { projection: { keystrokes: queries.map((query) => ({ query, rows: rowsOf(all, query).length })), totalScanBelowFourPasses: true, withinBudget: true } };
      },
    },
    "viewport-follows-selection": vector("viewport-follows-selection"),
    "page-home-end": vector("page-home-end"),
    "wheel-scrolls-without-selection": vector("wheel-scrolls-without-selection"),
    "single-press-selects-double-press-activates": vector("single-press-selects-double-press-activates"),
    "hover-follows-pointer": vector("hover-follows-pointer"),
    "list-model-keeps-identity": vector("list-model-keeps-identity"),
    "options-refresh-keeps-label": vector("options-refresh-keeps-label"),
    "list-model-filters-fifty-thousand": {
      oracle: (ctx) => {
        const { labels: all, query } = raw<{ labels: string[]; query: string }>(ctx);
        const rows = rowsOf(all, query);
        return { projection: { count: rows.length, selectedOption: rows[0] ?? null, scannedBelow: true } };
      },
    },
    "scroll-bar-thumb": vector("scroll-bar-thumb"),
  },
});
