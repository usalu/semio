/** 🟢️ The home overview tests of the 🏠️ home overview suite: the tile grid, its CSS and the pager of an opened page. */
import { expect, it } from "vitest";
import { transform } from "lightningcss";
import { homeLayout, pagerNeighbours } from "@semio-tech/course-react";
import { quizStylesheet as stylesheet } from "@semio-tech/course-react/stylesheet";
import pager from "../../../🧫️fixtures/🧭️pager/🔣️.json";

interface Declared {
  readonly query: string;
  readonly selector: string;
  readonly property: string;
}

/** 📚️ Every declaration of the selectors starting with `prefixes`, with the media or container query it sits in, read by `lightningcss` (the CSS engine Tailwind itself runs on). */
function declarations(css: string, prefixes: readonly string[]): readonly Declared[] {
  const found: Declared[] = [];
  const collect = (rules: readonly never[], query: string): void => {
    for (const rule of rules as readonly { readonly type: string; readonly value: { readonly selectors?: readonly { readonly type: string; readonly name?: string }[][]; readonly declarations?: { readonly declarations: readonly { readonly property: string }[] }; readonly rules?: never[]; readonly query?: unknown } }[]) {
      if (rule.type === "media" || rule.type === "container") collect(rule.value.rules ?? [], JSON.stringify(rule.value.query));
      if (rule.type !== "style") continue;
      for (const selector of rule.value.selectors ?? []) {
        const name = selector.map((part) => (part.type === "class" ? `.${part.name}` : "")).join("");
        if (prefixes.some((prefix) => name.startsWith(prefix))) for (const declaration of rule.value.declarations?.declarations ?? []) found.push({ query, selector: name, property: declaration.property });
      }
    }
  };
  transform({ filename: "🎨️.css", code: new TextEncoder().encode(css), visitor: { StyleSheet(sheet) { collect(sheet.rules as never, ""); } } });
  return found;
}

/** 🔵 Registers the home overview tests of the 🏠️ home overview suite. */
export function registerHomeOverviewTests(): void {
  it("lays the overview out as one strip of tiles at every width, never swiped", () => {
    for (const narrow of [false, true]) for (const medium of [false, true]) expect(homeLayout({ narrow, medium }).mode).toBe("strip");
  });
  it("styles the overview as one gapless container grid of tiles whose cells share a hairline, without any dock", () => {
    const rules = declarations(stylesheet, [".course-home-grid", ".course-tile", ".course-dock"]);
    const of = (selector: string): readonly string[] => rules.filter((rule) => rule.selector === selector && rule.query === "").map((rule) => rule.property);
    expect(of(".course-home-grid")).toEqual(expect.arrayContaining(["grid-template-rows", "grid-auto-rows", "grid-auto-flow"]));
    expect(stylesheet).toMatch(/\[data-layered-overview\] \{\s*container: course-home \/ inline-size;/u);
    expect(rules.filter((rule) => rule.selector === ".course-home-grid" && ["gap", "row-gap", "column-gap"].includes(rule.property))).toEqual([]);
    expect(rules.filter((rule) => rule.selector === ".course-dock")).toEqual([]);
    expect(rules.filter((rule) => ["border-radius", "box-shadow"].includes(rule.property))).toEqual([]);
    expect(stylesheet).toMatch(/\.course-home-card \{[^}]*display: flex;[^}]*flex-direction: column;/u);
  });
  for (const vector of pager.neighbours) {
    it(`finds the neighbours of ${vector.page} among ${vector.pages.length} pages with ${vector.closed.length} closed`, () => {
      const found = pagerNeighbours(vector.pages, vector.page, (page) => !(vector.closed as readonly string[]).includes(page), (page) => page.toUpperCase());
      expect([found.previous?.page ?? null, found.next?.page ?? null]).toEqual([vector.previous, vector.next]);
      if (found.next !== undefined) expect(found.next.title).toBe(found.next.page.toUpperCase());
    });
  }
}
