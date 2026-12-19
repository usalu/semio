/** 🌅️ The first view of the release document: the boot gate decides the language and the returning visitor with the rules the client decides with (the same cases, judged by the client's own `initialLocale` and `readPreferences` and, for the browser's list, by `i18next`'s negotiation), the welcome is the words the client's introduction opens with in every language and the language-neutral shell the names the language question asks with, the style is scoped to the view and survives a CSS compiler without a warning, the Content-Security-Policy hashes every inline block the view adds, the stylesheet no longer blocks the view, and the view weighs next to nothing.
 *
 * @see ./🌅️first-view.cases.json
 * @see ./🌅️first-view.schema.json
 * @see ../../🏗️builder/🌐️vite/🌅️first-view/🟦️.ts */
import Ajv from "ajv/dist/2020.js";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";
import { runInNewContext } from "node:vm";
import { describe, expect, it } from "vitest";
import { transformWithEsbuild } from "vite";
import { LOCALE_AUTONYMS, courseIntroduction, courseText, loadCourseLocales, initialLocale, localStore, readPreferences, type StorageArea } from "@semio-tech/course-react";
import type { CourseView } from "@semio-tech/course";
import { courseContentSecurityPolicy, courseFirstViewSpec } from "../../🏗️builder/🌐️vite/🟦️.ts";
import { FIRST_VIEW_FOOTER_PX, FIRST_VIEW_WIDE_PX, firstViewGateScript, firstViewMarkup, firstViewStyle, withFirstView } from "../../🏗️builder/🌐️vite/🌅️first-view/🟦️.ts";
import course from "../../🔣️.json" with { type: "json" };
import cases from "./🌅️first-view.cases.json" with { type: "json" };
import schema from "./🌅️first-view.schema.json" with { type: "json" };
import choice from "../../../../../🧰️framework/🛍️products/📚️course/🧫️fixtures/🌍️language-choice/🔣️.json" with { type: "json" };

const spec = courseFirstViewSpec;
const ID = "semio-first-view";

interface Gated { readonly view: string | null; readonly returning: boolean; readonly home: boolean; readonly lang: string | null }

/** 🚪️ Runs the gate in a bare JavaScript context that has only what a document head has. */
function gated(source: string, site: string | null, browser: readonly string[], storage: Readonly<Record<string, string>>, unreadable = false, hash = ""): Gated {
  const attributes = new Map<string, string>();
  const sandbox: Record<string, unknown> = {
    document: { documentElement: { setAttribute: (name: string, value: string) => attributes.set(name, value) } },
    localStorage: unreadable ? { getItem: () => { throw new Error("denied"); } } : { getItem: (key: string) => storage[key] ?? null },
  };
  sandbox.window = { navigator: { languages: browser, language: browser[0] ?? "" }, location: { hash } };
  sandbox.setTimeout = () => 0;
  runInNewContext(source, sandbox);
  return { view: attributes.get("data-first-view") ?? null, returning: attributes.has("data-first-view-returning"), home: attributes.has("data-first-view-home"), lang: attributes.get("lang") ?? null };
}
const gate = (site: string | null) => firstViewGateScript({ tenant: cases.tenant, languages: cases.languages, ...(site === null ? {} : { siteLanguage: site }) });

describe("🌅️ first view gate", () => {
  it("validates its cases as closed data", () => {
    const ajv = new Ajv({ strict: false, allErrors: true });
    expect(ajv.validate(schema, cases), JSON.stringify(ajv.errors)).toBe(true);
    expect(new Set(cases.cases.map((row) => row.id)).size).toBe(cases.cases.length);
    expect(ajv.validate(schema, { ...cases, extra: 1 })).toBe(false);
    expect(ajv.validate(schema, { ...cases, cases: [{ ...cases.cases[0], expected: { view: "de" } }] })).toBe(false);
    expect(cases.languages).toEqual(Object.keys(course.title));
    expect(cases.tenant).toBe(spec.tenant);
  });

  for (const row of cases.cases) {
    const storage = row.storage as Readonly<Record<string, string>>;
    const hash = "hash" in row ? String(row.hash) : "";
    it(`decides ${row.expected.view}${row.expected.returning ? ", returning" : ""}: ${row.id}`, () => {
      const found = gated(gate(row.site), row.site, row.browser, storage, "unreadable" in row && row.unreadable === true, hash);
      expect({ view: found.view, returning: found.returning, home: found.home }).toEqual(row.expected);
      expect(found.lang).toBe(row.expected.view === "choose" ? null : row.expected.view);
      if ("unreadable" in row && row.unreadable === true) return;
      const area: StorageArea = { get: (key: string) => storage[key] ?? null, set: () => undefined, remove: () => undefined, keys: () => Object.keys(storage), watch: () => () => undefined } as unknown as StorageArea;
      const store = localStore(area, cases.tenant);
      const wanted = readPreferences(store).locale ?? initialLocale(row.site ?? undefined, row.browser);
      expect({ view: wanted ?? "choose", returning: store.read("introduced") === true }).toEqual({ view: row.expected.view, returning: row.expected.returning });
    });
  }

  for (const vector of choice.sites) {
    it(`agrees with the language-choice vectors: ${vector.locale ?? "none"} for a site that names ${vector.site ?? "no language"} and a browser that lists ${vector.browser.join(", ") || "nothing"}`, () => {
      expect(gated(gate(vector.site), vector.site, vector.browser, {}).view).toBe(vector.locale ?? "choose");
    });
  }

  it("never lets a storage failure or a script-breaking value reach the document", () => {
    expect(gate("</script><script>x")).not.toContain("</script>");
    expect(gated(gate(null), null, ["de"], {}, true).view).toBe("de");
  });
});

describe("🌅️ first view markup", () => {
  const markup = firstViewMarkup(spec);
  const introduction = (locale: "en" | "de") => courseIntroduction(course as unknown as CourseView, locale).steps[0]!;
  const decoded = (html: string): string => html.replace(/&lt;/gu, "<").replace(/&gt;/gu, ">").replace(/&quot;/gu, '"').replace(/&amp;/gu, "&");
  const section = (language: string): string => new RegExp(`<section class="fv-welcome" lang="${language}">(.*?)</section>`, "u").exec(markup)![1]!;

  it("welcomes in every language with the words the client's introduction opens with", () => {
    for (const language of cases.languages as ("en" | "de")[]) {
      const step = introduction(language);
      const parts = [...section(language).matchAll(/<(h1|p)>(.*?)<\/\1>/gu)].map((part) => decoded(part[2]!));
      expect([parts[0], parts.slice(1).join("\n\n")]).toEqual([step.title, step.body]);
    }
  });

  it("frames the home of a returning visitor in every language with the client's own title and caption", async () => {
    await loadCourseLocales();
    const home = (language: string): string => new RegExp(`<section class="fv-home" lang="${language}">(.*?)</section>`, "u").exec(markup)![1]!;
    for (const language of cases.languages as ("en" | "de")[]) {
      const parts = [...home(language).matchAll(/<(h1|p)>(.*?)<\/\1>/gu)].map((part) => decoded(part[2]!));
      expect(parts).toEqual([course.title[language], courseText(language)("course.home.caption")]);
      expect(home(language).match(/<i><\/i>/gu)!.length).toBeGreaterThanOrEqual(3);
      expect(home(language)).not.toMatch(/learner|identity|score/iu);
    }
  });

  it("is language-neutral where no language is known: the course's title in every language, then each language in its own name", () => {
    const neutral = /<section class="fv-choose">(.*?)<\/section>/u.exec(markup)![1]!;
    const spans = (html: string): [string, string][] => [...html.matchAll(/<span lang="([a-z]+)">(.*?)<\/span>/gu)].map((span) => [span[1]!, decoded(span[2]!)]);
    expect(spans(/<h1>(.*?)<\/h1>/u.exec(neutral)![1]!)).toEqual(Object.entries(course.title));
    expect(spans(/<p class="fv-names">(.*?)<\/p>/u.exec(neutral)![1]!)).toEqual(cases.languages.map((language) => [language, LOCALE_AUTONYMS[language as "en" | "de"]]));
    expect(choice.neutral.choices.map((entry) => [entry.locale, entry.name])).toEqual(cases.languages.map((language) => [language, LOCALE_AUTONYMS[language as "en" | "de"]]));
  });

  it("is inert for assistive technology and for the pointer, and escapes what it is given", () => {
    expect(markup.startsWith(`<div id="${ID}" aria-hidden="true">`)).toBe(true);
    const hostile = firstViewMarkup({ ...spec, welcome: { en: "<b>&\"", de: "x" }, paragraphs: [{ en: "a < b", de: "y" }] });
    expect(hostile).toContain("&lt;b&gt;&amp;&quot;");
    expect(hostile).not.toContain("<b>");
    expect(firstViewStyle(spec)).toContain("pointer-events:none");
  });
});

describe("🌅️ first view style", () => {
  const css = firstViewStyle(spec);
  const rules = (source: string): string[] => {
    const found: string[] = [];
    let depth = 0, start = 0;
    for (let index = 0; index < source.length; index += 1) {
      if (source[index] === "{") { if (depth === 0) found.push(source.slice(start, index)); depth += 1; }
      else if (source[index] === "}") { depth -= 1; if (depth === 0) start = index + 1; }
    }
    return found;
  };
  const selectors = (source: string): string[] => rules(source).flatMap((prelude) => prelude.startsWith("@media") ? rules(source.slice(source.indexOf(prelude) + prelude.length + 1, source.lastIndexOf("}"))) : [prelude]).flatMap((prelude) => prelude.split(","));

  it("styles nothing but the view: every selector carries the view's id", () => {
    expect(selectors(css).length).toBeGreaterThan(8);
    for (const selector of selectors(css)) expect(selector, selector).toContain(`#${ID}`);
  });

  it("sets what the stylesheet that arrives later could change, on the view itself: position, box, font, colour, no shadow, no radius", () => {
    const own = rules(css).findIndex((prelude) => prelude === `#${ID}`);
    const body = css.split(`#${ID}{`)[1]!.split("}")[0]!;
    for (const property of ["position:fixed", "box-sizing:border-box", "margin:0", "padding:0", "font:", "background:", "color:", "box-shadow:none", "border-radius:0", "pointer-events:none", "visibility:visible"]) expect(body, property).toContain(property);
    expect(own).toBe(0);
    expect(css).not.toMatch(/var\(|url\(|@import|@font-face|--/u);
    expect(css).toContain(`bottom:${FIRST_VIEW_FOOTER_PX}px`);
    expect(css).toContain(`@media (min-width:${FIRST_VIEW_WIDE_PX}px)`);
  });

  it("is valid CSS for a compiler, without a warning, and keeps every rule", async () => {
    const compiled = await transformWithEsbuild(css, "first-view.css", { loader: "css", minify: true });
    expect(compiled.warnings).toEqual([]);
    expect(compiled.code.length).toBeGreaterThan(200);
    expect(compiled.code.match(/\{/gu)!.length).toBeGreaterThanOrEqual(rules(css).length);
  });

  it("covers the page with square, flat frame cells for a returning visitor at the home address, and only then", () => {
    expect(css).toContain(`html[data-first-view-home] #${ID}{top:0;bottom:0;left:0;right:0;`);
    expect(css).not.toMatch(/border-radius:(?!0)|box-shadow:(?!none)/u);
    expect(css).toContain(`html[data-first-view-home][data-first-view="en"] #${ID} .fv-home[lang="en"]`);
    expect(css).toContain(`#${ID} .fv-home{display:none}`);
  });

  it("shows exactly the section of the decided language, the neutral one for choose, and nothing to a returning visitor", () => {
    const shown = rules(css).find((prelude) => prelude.includes('.fv-welcome[lang="en"]'))!.split(",");
    expect(shown).toEqual(spec.languages.map((language) => `html[data-first-view="${language}"] #${ID} .fv-welcome[lang="${language}"]`));
    expect(css).toContain(`${shown.join(",")}{display:block}`);
    expect(css).toContain(`html[data-first-view="choose"] #${ID} .fv-choose{display:block}`);
    expect(css).toContain(`html[data-first-view-returning]:not([data-first-view-home]) #${ID}{display:none}`);
  });
});

describe("🌅️ first view in the release document", () => {
  const origin = "https://proctor.example";
  const head = `<!doctype html>\n<html>\n  <head>\n    <meta charset="UTF-8" />\n    <title>T</title>\n    <script type="module" crossorigin src="/assets/app.js"></script>\n    <link rel="stylesheet" crossorigin href="/assets/app.css">\n  </head>\n  <body>\n    <div id="root"><span>loading</span></div>\n    <script>reveal()</script>\n  </body>\n</html>\n`;
  const html = withFirstView(head, spec);
  const sha = (block: string): string => `'sha256-${createHash("sha256").update(block).digest("base64")}'`;

  it("puts the gate and the style in the head, then the view, then the stylesheet, before the client's root", () => {
    const [headPart, bodyPart] = html.split("<body>") as [string, string];
    expect(headPart.indexOf("<script>(function(){var d=document")).toBeGreaterThan(-1);
    expect(headPart.indexOf("<style>")).toBeGreaterThan(headPart.indexOf("<script>(function"));
    expect(headPart).not.toContain('rel="stylesheet"');
    expect(bodyPart.indexOf(`<div id="${ID}"`)).toBeLessThan(bodyPart.indexOf('<link rel="stylesheet" id="semio-play-styles"'));
    expect(bodyPart.indexOf('<link rel="stylesheet"')).toBeLessThan(bodyPart.indexOf('<div id="root">'));
    expect(bodyPart).toContain('<div id="root"><span>loading</span></div>');
    expect(html.match(/<link rel="stylesheet"/gu)).toHaveLength(1);
  });

  it("keeps the stylesheet's own attributes and never adds a second id", () => {
    expect(html).toContain('<link rel="stylesheet" id="semio-play-styles" crossorigin href="/assets/app.css">');
    const named = withFirstView(head.replace('rel="stylesheet" crossorigin', 'rel="stylesheet" id="mine" crossorigin'), spec);
    expect(named).toContain('id="mine"');
    expect(named).not.toContain('id="semio-play-styles"');
  });

  it("is sealed by the Content-Security-Policy like every inline block: both new blocks are hashed, with no unsafe allowance beyond the style attribute", () => {
    const policy = courseContentSecurityPolicy(html, origin);
    expect(policy).toContain(sha(firstViewGateScript(spec)));
    expect(policy).toContain(sha(firstViewStyle(spec)));
    expect(policy).toContain(sha("reveal()"));
    expect(policy).not.toContain("unsafe-eval");
    expect(policy).toContain("style-src-attr 'unsafe-inline'");
    expect(policy.match(/script-src[^;]*/u)![0]).not.toContain("unsafe");
    expect(policy.match(/style-src [^;]*/u)![0]).not.toContain("unsafe");
    const inline = [...html.matchAll(/<(script|style)(?![^>]*\ssrc=)[^>]*>([\s\S]*?)<\/\1>/gu)].map((block) => block[2]!);
    for (const block of inline) expect(policy, block.slice(0, 40)).toContain(sha(block));
  });

  it("weighs next to nothing: the view, its style and its gate together stay under 4 kB compressed, and are HTML, which no script budget charges", () => {
    const added = html.length - head.length;
    expect(gzipSync(Buffer.from(html.slice(html.indexOf("<script>(function(){var d=document"), html.indexOf("</style>") + 8) + firstViewMarkup(spec))).length).toBeLessThan(4096);
    expect(added).toBeGreaterThan(1000);
  });
});
