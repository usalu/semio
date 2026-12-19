/** 🌅️ Vite: the release document paints a welcome before the client has loaded. The browser meets the page's own words (the
 * introduction a first visit opens with) as static HTML with its critical style inline, so the first view stands while the
 * script and the stylesheet are still on the wire and the largest text of the page is the welcome, not the client's later
 * screen. The document assumes no language: it carries the welcome in every language of the course and a boot gate, an
 * inline script that reads what the client reads (the stored language, else the site's language, else the browser's) and
 * names the language to show — or `choose`, where none is known, which shows the course's title in every language and
 * the language names: the language-neutral shell. A visitor who read the introduction already sees no welcome: at the course's home address they see the home's
 * frame in their stored language instead (the bands, the page header with the course's title and caption, empty
 * sharp-cornered cells), made of the language and the appearance alone, no learner data; the client's own home then
 * replaces it where it stands.
 *
 * The view is a sibling of `#root`, fixed and inert, so the client does not hydrate it and cannot mismatch it: it
 * renders into `#root` as it always did, and the client takes the view off once its first screen has committed
 * ({@link releaseFirstView}); a fixed element leaving moves nothing, so the page does not shift. The view's style is scoped by its
 * own id and sets every property it uses, so the stylesheet that arrives later cannot restyle it. The stylesheet is
 * placed after the view in the body instead of in the head: the first paint no longer waits for it, and the page's
 * boot script reveals the client's content once it has applied.
 *
 * The inline style and script are hashed by the Content-Security-Policy like every other inline block, which is why this
 * runs before it. The markup is HTML, not script: no budget of script bytes charges it.
 *
 * @see ../../../../../../🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🌅️first-view/🟦️.ts — the client's side: the id and the release
 * @see ../../../../../../🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🌐️i18n/🟦️.ts — `initialLocale`, which the gate repeats
 * @see https://web.dev/articles/optimize-lcp */
import type { OwnedBuildPlugin } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🛠️build-tooling/🟦️.ts";
import { FIRST_VIEW_ELEMENT_ID } from "../../../../../../🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🌅️first-view/🟦️.ts";

/** 🌅️ What the first view is made of. */
export interface FirstViewSpec {
  readonly tenant: string;
  readonly siteLanguage?: string;
  readonly languages: readonly string[];
  readonly title: Readonly<Record<string, string>>;
  readonly welcome: Readonly<Record<string, string>>;
  readonly paragraphs: readonly Readonly<Record<string, string>>[];
  readonly caption: Readonly<Record<string, string>>;
}

/** 📱️ The width from which the welcome is a card in the middle of the page instead of a sheet above the footer. */
export const FIRST_VIEW_WIDE_PX = 720;

/** 🦶️ The height a phone's footer takes, which the sheet stands above. */
export const FIRST_VIEW_FOOTER_PX = 48;

const escaped = (text: string): string => text.replace(/&/gu, "&amp;").replace(/</gu, "&lt;").replace(/>/gu, "&gt;").replace(/"/gu, "&quot;");

/** 🚪️ The boot gate: an inline script that decides the language of the first view and whether the visitor is a returning one, with the rules the client decides with — stored preference, else the site's language, else the browser's, the first of them the course speaks — and puts them on `<html>` as `data-first-view` (a language, or `choose`), `data-first-view-returning`, `data-first-view-home` (a returning visitor with a stored or known language at the home address) and `lang`. A view still standing after fifteen seconds is taken off, so a client that never arrives leaves its own message uncovered. */
export function firstViewGateScript(spec: Pick<FirstViewSpec, "tenant" | "siteLanguage" | "languages">): string {
  const literal = (value: unknown): string => JSON.stringify(value).replace(/</gu, "\\u003c");
  return `(function(){var d=document.documentElement,L=${literal(spec.languages)},S=${literal(spec.siteLanguage ?? null)},K=${literal(`semio.course.${spec.tenant}.`)};function r(k){try{return JSON.parse(localStorage.getItem(K+k))}catch(e){return null}}function p(x){x=String(x).toLowerCase().split("-")[0];return L.indexOf(x)<0?null:x}var f=r("preferences"),l=f&&typeof f==="object"&&!Array.isArray(f)&&typeof f.locale==="string"&&L.indexOf(f.locale)>=0?f.locale:null;if(!l){var n=window.navigator,c=(S?[S]:[]).concat(n.languages&&n.languages.length>0?n.languages:[n.language]);for(var i=0;i<c.length&&!l;i++)l=p(c[i])}d.setAttribute("data-first-view",l||"choose");if(l)d.setAttribute("lang",l);if(r("introduced")===true){d.setAttribute("data-first-view-returning","");var h=(window.location||{}).hash;if(l&&(!h||h==="#"))d.setAttribute("data-first-view-home","");setTimeout(function(){var e=document.getElementById(${literal(FIRST_VIEW_ELEMENT_ID)});if(e&&e.parentNode)e.parentNode.removeChild(e)},15000)}})();`;
}

/** 🎨️ The critical style of the first view: scoped by its id, every property it relies on set here, the system font stack (never the page's web font, which would reflow it when it arrives), colours of both appearances, square and flat like the rest of the course. */
export function firstViewStyle(spec: Pick<FirstViewSpec, "languages">): string {
  const id = `#${FIRST_VIEW_ELEMENT_ID}`;
  const ink = "rgba(0,17,23,.5)";
  const paper = "rgba(247,243,227,.5)";
  const shows = spec.languages.map((language) => `html[data-first-view="${language}"] ${id} .fv-welcome[lang="${language}"]`).join(",");
  const homes = spec.languages.map((language) => `html[data-first-view-home][data-first-view="${language}"] ${id} .fv-home[lang="${language}"]`).join(",");
  const line = "rgba(0,17,23,.35)";
  const lineDark = "rgba(247,243,227,.35)";
  return [
    `${id}{display:none;position:fixed;z-index:1;left:0;right:0;bottom:${FIRST_VIEW_FOOTER_PX}px;box-sizing:border-box;margin:0;padding:0;visibility:visible;pointer-events:none;overflow:hidden;background:#f7f3e3;color:#001117;border:0;border-top:1px solid ${ink};border-radius:0;box-shadow:none;font:16px/1.5 system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;letter-spacing:0;text-align:left;text-transform:none}`,
    `html.dark ${id}{background:#001117;color:#f7f3e3;border-top-color:${paper}}`,
    `${id} *{box-sizing:border-box;margin:0;padding:0;font:inherit}`,
    `${id} section{display:none}`,
    `${id} h1{display:block;padding:16px 16px 0;font-size:1.125rem;line-height:1.3;font-weight:600}`,
    `${id} p{display:block;padding:12px 16px 16px;text-wrap:pretty}`,
    `${id} .fv-names{display:block;padding:0 16px 16px;opacity:.7}`,
    `html[data-first-view] ${id}{display:block}`,
    `html[data-first-view-returning]:not([data-first-view-home]) ${id}{display:none}`,
    `${shows}{display:block}`,
    `${id} .fv-home{display:none}`,
    `html[data-first-view-home] ${id}{top:0;bottom:0;left:0;right:0;width:auto;max-width:none;transform:none;border:0}`,
    `html[data-first-view-home][data-first-view] ${id} .fv-welcome[lang],html[data-first-view-home][data-first-view] ${id} .fv-choose{display:none}`,
    `${id} .fv-bar,${id} .fv-foot{display:flex}`,
    `${id} .fv-bar em,${id} .fv-foot em{display:block;flex:none;width:92px;border-right:1px solid ${line}}`,
    `html.dark ${id} .fv-bar em,html.dark ${id} .fv-foot em{border-color:${lineDark}}`,
    `${homes}{display:flex;flex-direction:column;height:100%}`,
    `${id} .fv-bar,${id} .fv-foot{flex:none;display:block;height:48px;background:rgba(204,205,193,.64)}`,
    `${id} .fv-bar{border-bottom:1px solid ${line}}`,
    `${id} .fv-foot{border-top:1px solid ${line}}`,
    `${id} .fv-home h1{padding:12px 20px;margin:0;font-size:24px;line-height:27.6px;font-weight:600;background:rgba(0,17,23,.07)}`,
    `${id} .fv-head{flex:none;display:block;padding:12px 10px}`,
    `${id} .fv-home p{padding:10px 20px;font-size:16px;line-height:23.2px;letter-spacing:.06em}`,
    `${id} .fv-cells{flex:1;min-height:0;display:grid;grid-template-columns:1fr;grid-auto-rows:minmax(0,1fr);overflow:hidden}`,
    `${id} .fv-cells i{display:block;border:1px solid ${line};margin:0 0 -1px;min-height:0}`,
    `html.dark ${id} .fv-bar,html.dark ${id} .fv-foot{background:rgba(40,52,56,.64);border-color:${lineDark}}`,
    `html.dark ${id} .fv-home h1{background:rgba(247,243,227,.1)}`,
    `html.dark ${id} .fv-cells i{border-color:${lineDark}}`,
    `html[data-first-view="choose"] ${id} .fv-choose{display:block}`,
    `@media (min-width:${FIRST_VIEW_WIDE_PX}px){html:not([data-first-view-home]) ${id}{left:50%;right:auto;top:50%;bottom:auto;width:28rem;max-width:calc(100% - 32px);transform:translate(-50%,-50%);border:1px solid ${ink}}html.dark:not([data-first-view-home]) ${id}{border-color:${paper}}${id} .fv-bar,${id} .fv-foot{height:36px}${id} .fv-bar em,${id} .fv-foot em{width:110px}${id} .fv-head{display:flex;align-items:flex-start;padding:5.76px 4.8px}${id} .fv-home h1{padding:5.76px 9.6px;font-size:24px;white-space:nowrap}${id} .fv-home p{flex:none;width:680px;max-width:calc(100% - 380px);padding:4.8px 9.6px;font-size:14.4px;line-height:23px}${id} .fv-cells{grid-template-columns:repeat(6,1fr)}${id} .fv-cells i:nth-child(-n+2){grid-column:span 3;grid-row:span 2}${id} .fv-cells i:nth-child(n+3){grid-column:span 2}${id} .fv-cells i{margin:0 -1px -1px 0}}`,
  ].join("");
}

/** 🌅️ The markup of the first view: the welcome of every language as a section of its own language, the home's frame of every language for a returning visitor, and the language-neutral one — the title in every language and the names of the languages, each in its own. */
export function firstViewMarkup(spec: FirstViewSpec): string {
  const names = (language: string): string => new Intl.DisplayNames([language], { type: "language" }).of(language) ?? language;
  const sections = spec.languages.map((language) => `<section class="fv-welcome" lang="${language}"><h1>${escaped(spec.welcome[language]!)}</h1>${spec.paragraphs.map((paragraph) => `<p>${escaped(paragraph[language]!)}</p>`).join("")}</section>`);
  const neutral = `<section class="fv-choose"><h1>${spec.languages.map((language) => `<span lang="${language}">${escaped(spec.title[language]!)}</span>`).join(" · ")}</h1><p class="fv-names">${spec.languages.map((language) => `<span lang="${language}">${escaped(names(language))}</span>`).join(" · ")}</p></section>`;
  const homes = spec.languages.map((language) => `<section class="fv-home" lang="${language}"><div class="fv-bar"><em></em><em></em><em></em><em></em></div><div class="fv-head"><h1>${escaped(spec.title[language]!)}</h1><p>${escaped(spec.caption[language]!)}</p></div><div class="fv-cells"><i></i><i></i><i></i><i></i><i></i></div><div class="fv-foot"><em></em></div></section>`);
  return `<div id="${FIRST_VIEW_ELEMENT_ID}" aria-hidden="true">${sections.join("")}${neutral}${homes.join("")}</div>`;
}

const STYLESHEET = /[ \t]*<link rel="stylesheet"([^>]*)>\n?/u;

/** 🌅️ The release document with the first view: the gate and the style in the head, the view then the stylesheet before `#root`. */
export function withFirstView(html: string, spec: FirstViewSpec): string {
  const sheet = STYLESHEET.exec(html);
  const link = sheet === null ? "" : `<link rel="stylesheet"${sheet[1]!.includes(" id=") ? "" : ' id="semio-play-styles"'}${sheet[1]}>\n    `;
  const headed = html.replace(STYLESHEET, "").replace("</head>", `  <script>${firstViewGateScript(spec)}</script>\n    <style>${firstViewStyle(spec)}</style>\n  </head>`);
  return headed.replace('<div id="root">', `${firstViewMarkup(spec)}\n    ${link}<div id="root">`);
}

/** 🌅️ The plugin; `spec` is what the document welcomes with. It must come before the plugin that seals the document with its Content-Security-Policy, which hashes the inline blocks this adds. */
export function courseFirstViewVitePlugin(spec: FirstViewSpec): OwnedBuildPlugin {
  return {
    name: "architecture-course-first-view",
    apply: "build",
    enforce: "post",
    transformIndexHtml: { order: "post", handler: (html) => withFirstView(html, spec) },
  };
}
