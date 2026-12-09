/** 🖼️ Subject adapter of the deck-rendering case: the real `PresentationDeck` mounted in a jsdom window, queried with the committed XPath list.
 *
 * @see ./🥒️.feature
 * @see ./🐍️.py — the lxml and html5lib reference that reads the serialized markup
 * @see ../../🎯️targets/⚛️react/🟦️.tsx
 * @see https://developer.mozilla.org/docs/Web/XPath
 */
import { intro } from "@semio-tech/presentation";
import { mountPresentation, unmountPresentation } from "@semio-tech/presentation-react";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { JSDOM } from "jsdom";
import { act } from "react";

const VECTORS = "shared://🖼️deck-rendering/🔣️.json";
const SNAPSHOT = 7;

type Query = { readonly id: string; readonly xpath: string; readonly kind: "count" | "present"; readonly expected: number | boolean };
type Deck = { readonly id: string; readonly options: Readonly<Record<string, boolean>>; readonly intro: unknown; readonly queries: readonly Query[] };
type Rule = { readonly id: string; readonly pattern: string; readonly present: boolean };
type Vectors = { readonly decks: readonly Deck[]; readonly stylesheet: { readonly stylesheet: string; readonly rules: readonly Rule[] } };

/** 🧫️ The committed decks, queries and stylesheet rules. */
function vectors(ctx: AdapterContext): Vectors {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Vectors;
}

/** 🪟️ The jsdom window every deck is mounted in; its constructors become the globals reveal.js and React read. */
function window(): JSDOM["window"] {
  const holder = globalThis as unknown as Record<string, unknown>;
  if (holder.__deckWindow !== undefined) return holder.__deckWindow as JSDOM["window"];
  const dom = new JSDOM("<!doctype html><html><body></body></html>", { pretendToBeVisual: true, url: "http://localhost/" });
  for (const key of Object.getOwnPropertyNames(dom.window)) if (!(key in globalThis)) try { holder[key] = (dom.window as unknown as Record<string, unknown>)[key]; } catch { continue; }
  Object.assign(holder, { window: dom.window, document: dom.window.document, navigator: dom.window.navigator, IS_REACT_ACT_ENVIRONMENT: true, __deckWindow: dom.window });
  return dom.window;
}

/** 📐️ One query answered against the live DOM: the size of its node snapshot, or whether it is not empty. */
function answer(query: Query): number | boolean {
  const found = window().document.evaluate(query.xpath, window().document, null, SNAPSHOT, null).snapshotLength;
  return query.kind === "count" ? found : found > 0;
}

/** 🖼️ Mounts one deck, answers its queries and returns the markup it serialized. */
async function mounted(deck: Deck): Promise<{ readonly html: string; readonly answers: Record<string, number | boolean> }> {
  const { document } = window();
  const container = document.createElement("div");
  document.body.appendChild(container);
  try {
    await act(async () => {
      mountPresentation(container, intro(deck.intro as Parameters<typeof intro>[0]), deck.options as Parameters<typeof mountPresentation>[2]);
    });
    const answers = Object.fromEntries(deck.queries.map((query) => [query.id, answer(query)]));
    for (const query of deck.queries) assert.equal(answers[query.id], query.expected, `${deck.id}: ${query.id}`);
    return { html: container.innerHTML, answers };
  } finally {
    unmountPresentation();
    container.remove();
  }
}

/** 🎨️ The global stylesheet with its relative imports inlined, in order. */
function stylesheet(path: string): string {
  return readFileSync(path, "utf8").replace(/^@import "(\.[^"]+)";$/gmu, (_line, relative: string) => stylesheet(join(dirname(path), relative)));
}

/** 🧪️ The stylesheet rules the mounted decks rely on. */
function rules(document: Vectors["stylesheet"]): Record<string, boolean> {
  const source = stylesheet(join(dirname(fileURLToPath(import.meta.url)), document.stylesheet));
  return Object.fromEntries(document.rules.map((rule) => {
    const found = new RegExp(rule.pattern, "su").test(source);
    assert.equal(found, rule.present, `stylesheet rule ${rule.id}`);
    return [rule.id, found];
  }));
}

/** 🏗️ The scenario that mounts the named decks and hands their markup to the reference. */
function scenario(ids: readonly string[], withStylesheet = false) {
  return async (ctx: AdapterContext) => {
    const document = vectors(ctx), pages: Record<string, string> = {}, projection: Record<string, unknown> = {};
    for (const id of ids) {
      const deck = document.decks.find((candidate) => candidate.id === id);
      assert.ok(deck !== undefined, `deck ${id} is not committed`);
      const { html, answers } = await mounted(deck);
      pages[id] = html;
      projection[id] = answers;
    }
    if (withStylesheet) rules(document.stylesheet);
    return { raw: JSON.stringify(pages), projection };
  };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "deck-fits-its-host": { subject: scenario(["expanded"], true) },
    "flow-slides-stay-interactive": { subject: scenario(["flow", "unmatched"]) },
    "intro-morph-dom": { subject: scenario(["layered", "morph"]) },
    "morph-text-sizes": { subject: scenario(["sizes"]) },
  },
});
