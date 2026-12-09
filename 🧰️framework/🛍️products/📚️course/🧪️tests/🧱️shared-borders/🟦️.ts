/** 🧱️ Subject adapter of the shared-borders case: the components of `@semio-tech/course-react` are rendered to static markup and read back through jsdom, the stylesheet is read by lightningcss and the sources of the pages as text.
 *
 * @see ./🥒️.feature
 * @see ../../🎯️targets/⚛️react/🔨️modules/🪟️chrome/🟦️.tsx
 * @see ../../../../🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css
 */
import { deepStrictEqual, equal, match, notEqual, ok, doesNotMatch } from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createElement as h, type ReactElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { JSDOM } from "jsdom";
import { transform } from "lightningcss";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { overviewCardChipClass } from "@semio-tech/ui-react/chrome";
import type { SheetClassificationTask } from "@semio-tech/course";
import { BodyButton, CELL, CardLink, CardSection, ClassificationTaskView, CourseCard, GROUP, GuessField, ProblemNote, RowList, Segments, courseText } from "@semio-tech/course-react";
import { quizStylesheet as stylesheet } from "@semio-tech/course-react/stylesheet";
import { LoadFallback } from "../../🎯️targets/⚛️react/🔨️modules/📚️app/🛟️load-fallback/🟦️.tsx";

const BORDER = /(?:^|\s)border(?:\s|$)/u;
const BORDERISH = /(?:^|\s)border(?:-[a-z]+)?(?:\s|$)/u;
const text = courseText("en");
const label = (en: string, de: string) => ({ en, de });
const noop = () => undefined;
const source = (path: string): string => readFileSync(new URL(`../../🎯️targets/⚛️react/🔨️modules/${path}`, import.meta.url), "utf8");

const PLACES: SheetClassificationTask = {
  kind: "classification",
  id: "places",
  title: label("Places", "Orte"),
  prompt: label("Assign each place.", "Ordne jeden Ort zu."),
  categories: [
    { id: "dry", label: label("Dry", "Trocken") },
    { id: "wet", label: label("Wet", "Nass") },
  ],
  items: [
    { id: "desert", label: label("Desert", "Wüste") },
    { id: "fjord", label: label("Fjord", "Fjord") },
  ],
};

/** 🧭️ The document of the static markup of an element. */
function rendered(element: ReactElement): Document {
  return new JSDOM(`<!doctype html><body>${renderToStaticMarkup(element)}</body>`).window.document;
}

/** 🧱️ The children of a parent that are cells of its border group. */
function cells(parent: Element): Element[] {
  return [...parent.children].filter((child) => child.hasAttribute("data-shared-border-cell"));
}

/** 🗂️ The declarations of every class selector of the stylesheet, as lightningcss parses it. */
function declarations(): Map<string, Set<string>> {
  type Selector = { readonly type: string; readonly name?: string };
  type Style = { readonly value: { readonly selectors?: readonly (readonly Selector[])[]; readonly declarations?: { readonly declarations: readonly { readonly property: string; readonly value?: { readonly propertyId?: { readonly property: string } } }[] } } };
  const declared = new Map<string, Set<string>>();
  transform({
    filename: "🎨️.css",
    code: new TextEncoder().encode(stylesheet),
    visitor: {
      Rule: {
        style(rule) {
          const { value } = rule as unknown as Style;
          for (const selector of value.selectors ?? []) {
            const key = selector.map((part) => (part.type === "class" ? `.${part.name}` : part.type === "combinator" ? " " : "?")).join("");
            const set = declared.get(key) ?? new Set<string>();
            for (const declaration of value.declarations?.declarations ?? []) set.add(declaration.value?.propertyId?.property ?? declaration.property);
            declared.set(key, set);
          }
        },
      },
    },
  });
  return declared;
}

/** 🚫️ The border properties a selector declares. */
function borders(declared: Map<string, Set<string>>, selector: string): string[] {
  return [...(declared.get(selector) ?? [])].filter((property) => property.startsWith("border"));
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "flush-and-plain-cards": {
      subject: () => {
        const flush = rendered(h(CourseCard, { flush: true, id: "flush", card: "flush", icon: null, title: "Flush" }, h(CardSection, null, "one"), h(RowList, null, h("li", { ...CELL }, "row"))));
        const content = flush.querySelector('[data-slot="course-card-content"]')!;
        equal(content.getAttribute("data-shared-border-group"), "");
        equal(content.getAttribute("data-orientation"), "vertical");
        doesNotMatch(content.className, /gap-double/u);
        equal(cells(content).length, 2);
        doesNotMatch(flush.querySelector('[data-slot="window-chrome-body"]')?.className ?? "", /p-double/u);
        const plain = rendered(h(CourseCard, { id: "plain", card: "plain", icon: null, title: "Plain" }, h("p", null, "text")));
        const body = plain.querySelector('[data-slot="course-card-content"]')!;
        ok(body.hasAttribute("data-shared-border-group"));
        equal(body.children.length, 1);
        ok(body.firstElementChild!.hasAttribute("data-shared-border-cell"));
        match(body.firstElementChild!.className, /p-double/u);
        return { projection: { flushCells: cells(content).length, plainCells: body.children.length } };
      },
    },
    "row-lists": {
      subject: () => {
        const flush = rendered(h(RowList, { as: "ol", "aria-label": "rows" }, h("li", { ...CELL }, "a"), h("li", { ...CELL }, "b")));
        const list = flush.querySelector('[aria-label="rows"]')!;
        ok(list.hasAttribute("data-shared-border-group"));
        ok(list.hasAttribute("data-shared-border-cell"));
        doesNotMatch(list.className, BORDER);
        for (const row of list.querySelectorAll("li")) doesNotMatch(row.className, BORDERISH);
        const framed = rendered(h(RowList, { framed: true, "aria-label": "framed" }, h("li", { ...CELL }, "a"), h("li", { ...CELL }, "b")));
        const frame = framed.querySelector('[aria-label="framed"]')!;
        ok(frame.hasAttribute("data-shared-border-frame"));
        equal(frame.getAttribute("data-orientation"), "vertical");
        equal(frame.getAttribute("data-shared-border-edges"), "top right bottom left");
        ok(!frame.hasAttribute("data-shared-border-group"));
        doesNotMatch(frame.className, BORDER);
        return { projection: { flushRows: list.querySelectorAll("li").length, framedEdges: frame.getAttribute("data-shared-border-edges") } };
      },
    },
    segments: {
      subject: () => {
        const options = [
          { value: "a", label: "A" },
          { value: "b", label: "B" },
        ];
        const framed = rendered(h(Segments, { label: "framed", options, value: "a", onChange: noop })).querySelector('[aria-label="framed"]')!;
        ok(framed.hasAttribute("data-shared-border-frame"));
        doesNotMatch(framed.className, BORDER);
        equal(cells(framed).length, 2);
        const flush = rendered(h(Segments, { flush: true, label: "flush", options, value: "a", onChange: noop })).querySelector('[aria-label="flush"]')!;
        ok(flush.hasAttribute("data-shared-border-group"));
        ok(flush.hasAttribute("data-shared-border-cell"));
        doesNotMatch(flush.className, BORDER);
        equal(cells(flush).length, 2);
        ok(flush.className.split(" ").includes("flex-wrap"));
        ok(flush.hasAttribute("data-shared-border-wrap"));
        ok(framed.hasAttribute("data-shared-border-wrap"));
        return { projection: { framedCells: cells(framed).length, flushCells: cells(flush).length } };
      },
    },
    "numeric-guess": {
      subject: () => {
        const quantity = { label: label("Power", "Leistung"), unit: "W", scale: "logarithmic" as const, prefixed: true, additive: true };
        const document = rendered(h("div", { ...GROUP }, h(GuessField, { id: "power", name: "Power", quantity, value: undefined, onCommit: noop, text, locale: "en" })));
        const field = document.querySelector("input")!;
        const units = document.querySelector("select")!;
        ok(field.closest(".course-guess")!.hasAttribute("data-shared-border-cell"));
        deepStrictEqual(cells(field.parentElement!), [field, units]);
        return { projection: { cells: cells(field.parentElement!).map((cell) => cell.tagName) } };
      },
    },
    "row-button-and-note": {
      subject: () => {
        const document = rendered(h("div", null, h(BodyButton, { row: true, icon: "arrow-right", onClick: noop }, "Show now"), h(ProblemNote, { cell: true, problem: { message: "Broken" }, text })));
        const button = document.querySelector("button")!;
        ok(button.hasAttribute("data-shared-border-cell"));
        doesNotMatch(button.className, BORDER);
        match(button.className, /\bw-full\b/u);
        const note = document.querySelector('[role="alert"]')!;
        ok(note.hasAttribute("data-shared-border-cell"));
        doesNotMatch(note.className, BORDER);
        return { projection: { button: button.tagName, note: note.getAttribute("role") } };
      },
    },
    "controls-as-boxes": {
      subject: () => {
        const document = rendered(
          h(
            "div",
            null,
            h(BodyButton, { icon: "arrow-right", onClick: noop }, "Plain"),
            h("div", { ...GROUP, className: "course-tiles" }, h(BodyButton, { row: true, icon: "arrow-right", onClick: noop }, "Tile")),
            h(CardLink, { icon: "arrow-right", href: "#x" }, "Link"),
            h(ProblemNote, { problem: { message: "Broken", detail: "why" }, text }),
            h(Segments, { label: "choice", options: [{ value: "a", label: "A" }], value: "a", onChange: noop }),
          ),
        );
        const buttons = [...document.querySelectorAll("button")];
        const plain = buttons.find((button) => (button.textContent ?? "").includes("Plain"))!;
        ok(plain.hasAttribute("data-shared-border-frame"));
        ok(!plain.hasAttribute("data-shared-border-edges"));
        const tile = buttons.find((button) => (button.textContent ?? "").includes("Tile"))!;
        ok(tile.hasAttribute("data-shared-border-cell"));
        ok(!tile.hasAttribute("data-shared-border-frame"));
        for (const borderless of [document.querySelector("a")!, document.querySelector("summary")!]) {
          ok(borderless.hasAttribute("data-shared-border-frame"));
          equal(borderless.getAttribute("data-shared-border-edges"), "");
        }
        const owned = new Set(overviewCardChipClass.split(/\s+/u));
        for (const control of document.querySelectorAll("button, a")) doesNotMatch(control.className.split(/\s+/u).filter((token) => !owned.has(token)).join(" "), /(?:^|\s)focus(?:-visible|-within)?:(?:ring|outline|border|underline)/u);
        return { projection: { plain: "frame", tile: "cell", link: "borderless", summary: "borderless" } };
      },
    },
    "classification-cells": {
      subject: () => {
        const document = rendered(h(ClassificationTaskView, { task: PLACES, answer: { kind: "classification", assignments: { fjord: "wet" } }, onAnswer: noop, text, locale: "en" }));
        const root = document.querySelector(".course-classify")!;
        ok(root.hasAttribute("data-shared-border-group"));
        deepStrictEqual(cells(root).map((cell) => cell.className.includes("course-pool") || cell.className.includes("course-categories")), [true, true]);
        const rows = [...document.querySelectorAll(".course-chip")];
        for (const row of rows) {
          ok(row.hasAttribute("data-shared-border-cell"));
          ok(row.hasAttribute("data-shared-border-group"));
          doesNotMatch(row.className, BORDERISH);
          const select = row.querySelector("select")!;
          match(select.className, /\bcourse-cell\b/u);
          ok(select.hasAttribute("data-shared-border-cell"));
          doesNotMatch(select.className, BORDER);
        }
        doesNotMatch(document.querySelector(".course-pool")?.className ?? "", /dashed/u);
        const categories = document.querySelector(".course-categories")!;
        ok(categories.hasAttribute("data-shared-border-group"));
        doesNotMatch(categories.className, /\bgap-|\bp-double\b/u);
        const bins = document.querySelector(".course-bins")!;
        ok(bins.hasAttribute("data-shared-border-group"));
        deepStrictEqual([...bins.children].map((bin) => bin.hasAttribute("data-shared-border-cell") && bin.hasAttribute("data-shared-border-group")), [true, true]);
        for (const bin of bins.children) doesNotMatch(bin.className, BORDERISH);
        doesNotMatch(stylesheet, /\.course-bins \{[^}]*gap/u);
        return { projection: { rows: rows.length, bins: bins.children.length } };
      },
    },
    "stylesheet-state-lines": {
      subject: () => {
        const declared = declarations();
        ok(/\.course-cell \{[^}]*align-self: stretch;[^}]*border: 0;[^}]*border-radius: 0;[^}]*\}/u.test(stylesheet));
        doesNotMatch(stylesheet, /\.course-cell \{[^}]*border-inline/u);
        doesNotMatch(stylesheet, /\.course-cell:focus/u);
        doesNotMatch(stylesheet, /:focus-visible[^{]*\{[^}]*(?:outline|border-color|box-shadow)/u);
        doesNotMatch(stylesheet, /\.course-skip-link:focus/u);
        doesNotMatch(stylesheet, /:hover[^{]*\{[^}]*border-color/u);
        for (const row of [".course-slot", ".course-step", ".course-steps"]) deepStrictEqual(borders(declared, row), []);
        ok(!stylesheet.includes("--shared-border-flow"));
        for (const control of [".course-chip ?", ".course-slot ?", ".course-sort-up", ".course-sort-down"]) deepStrictEqual(borders(declared, control), []);
        doesNotMatch(stylesheet, /\[data-shared-border-cell\][^{]*\{[^}]*border-inline-(?:end|start): var\(--stroke-hairline\)/u);
        doesNotMatch(stylesheet, /\.course-guess[^{]*\{[^}]*dashed/u);
        match(stylesheet, /\.course-guess-entry > input\.course-input:read-only \{\s*background: transparent;/u);
        return { projection: { selectors: declared.size > 0 } };
      },
    },
    "stylesheet-hairlines": {
      subject: () => {
        const declared = declarations();
        deepStrictEqual(borders(declared, ".course-alert"), []);
        match(stylesheet, /\.course-field > input\.course-input \{[^}]*border: 0;/u);
        ok(!/\.course-guess \{[^}]*border-inline-start/u.test(stylesheet.slice(0, stylesheet.indexOf("@container"))));
        match(stylesheet, /"grip guess guess up down"/u);
        match(stylesheet, /\[data-card-stack\] > \[data-overview-card\]:last-child \{[^}]*flex: 1 1 auto;/u);
        doesNotMatch(stylesheet, /border-block-(?:end|start): var\(--stroke-default\)/u);
        ok(declared.get(".course-histogram")?.has("border-block-end"));
        ok(declared.get(".course-histogram .course-column")?.has("border-block-end-width"));
        for (const [selector, properties] of declared) if (/^\.course-(?:page-picker|tiles)\b|(?:^| )\.course-guess$/u.test(selector)) deepStrictEqual([...properties].filter((property) => /^border(?:-block|-inline|$)/u.test(property)), []);
        return { projection: { histogram: true } };
      },
    },
    "fallback-and-page-sources": {
      subject: () => {
        const document = rendered(h(LoadFallback, { failed: true, onRetry: noop, onReload: noop }));
        for (const button of document.querySelectorAll("button")) doesNotMatch(button.className, BORDERISH);
        const groups = document.querySelectorAll("section[lang] > [data-shared-border-cells]");
        equal(groups.length, 2);
        for (const group of groups) {
          doesNotMatch(group.className, /\bgap-/u);
          equal(group.getAttribute("data-shared-border-edges"), "top right bottom left");
          equal(cells(group).length, 2);
        }
        const quizPage = source("📖️quiz-page/🟦️.tsx");
        doesNotMatch(quizPage, /CardAction[^>]*border-e/u);
        equal(quizPage.match(/<CardAction[^>]*\{\.\.\.CELL\}/gu)?.length, 3);
        match(source("🏁️results/🟦️.tsx"), /className="course-results flex flex-col"/u);
        const run = source("▶️run/🟦️.tsx");
        doesNotMatch(run, /<CardSection>\s*<ClockWatch/u);
        match(run, /<ClockWatch[^>]*\/> : null\}\s*<\/CardSection>/u);
        notEqual(groups.length, 0);
        return { projection: { fallbackGroups: groups.length, footerCells: 3 } };
      },
    },
  },
});
