/** 📄️ The documents of a static playground site: the start page (also served as `404.html`) and one entry page per editor. */

import colors from "../../../../../../🔨️modules/🖱️ui/🎨️styling/🔣️.json" with { type: "json" };
import { semioHostBootHeadTags } from "../../../../../../🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🚀️boot-html/🟦️.ts";
import { RUNTIME_ASSET_ROUTES_META, RUNTIME_BASE_META } from "../../../../../../🔨️modules/🖼️assets/🌐️published-page/🟦️.ts";
import texts from "../🔣️.json" with { type: "json" };
import { browserSupportV1, UNSUPPORTED_BROWSER_TEXTS_V1, unsupportedBrowserScriptV1 } from "../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/🟦️.ts";
import { SITE_ELEMENT_ID, siteEditorAddressV1, type EmbeddedSiteV1, type SiteEditorV1, type SiteTextsV1 } from "../🟦️.ts";

export type PlaygroundSiteV1 = Readonly<{ version: 1; title: SiteTextsV1; purpose: SiteTextsV1; icon: string; budgetBytes: number; releaseAssets?: boolean; staticLocalStorage?: boolean; engines?: readonly string[]; editors: readonly (SiteEditorV1 & Readonly<{ picture: string }>)[] }>;
export type SiteLocaleV1 = keyof SiteTextsV1;

const LOCALES = texts.locales.map((locale) => locale.id) as SiteLocaleV1[];
export const SITE_ICON_PATH = "site/icon.svg";
export const sitePicturePath = (variant: string): string => `site/${variant}.svg`;

const escape = (text: string): string => text.replace(/&/gu, "&amp;").replace(/</gu, "&lt;").replace(/>/gu, "&gt;").replace(/"/gu, "&quot;");
const data = (value: unknown): string => JSON.stringify(value).replace(/</gu, "\\u003c");
const joined = (text: SiteTextsV1): string => [...new Set(LOCALES.map((locale) => text[locale]))].join(" · ");
const spans = (text: SiteTextsV1): string => LOCALES.map((locale) => `<span lang="${locale}">${escape(text[locale])}</span>`).join("");
const editorTitle = (name: SiteTextsV1, title: SiteTextsV1): SiteTextsV1 => ({ en: `${name.en} – ${title.en}`, de: `${name.de} – ${title.de}` });
const head = (title: SiteTextsV1, description: SiteTextsV1, icon: string): string =>
  `<title>${escape(joined(title))}</title>\n<meta name="description" content="${escape(joined(description))}">\n<link rel="icon" href="/${icon}" type="image/svg+xml">`;

const palette = colors.colors as Record<string, string>;

const LANGUAGE_STYLE = `[data-lang=en] span[lang=de],[data-lang=de] span[lang=en]{display:none}`;

const START_STYLE = `
:root{--fg:${palette.dark};--bg:#f7f3e3;--accent:${palette.primary};--line:${palette["gray-400"]}}
:root.dark{--fg:#f7f3e3;--bg:${palette.dark};--line:${colors.marks.dark.muted}}
html,body{height:auto;min-height:100%;overflow:auto}
body{margin:0;font-family:Anta,system-ui,sans-serif;line-height:1.5;color:var(--fg);background:var(--bg);overflow-wrap:anywhere;hyphens:auto}
header,main{max-width:64rem;margin:0 auto;padding:1rem}
header{display:flex;flex-wrap:wrap;gap:1rem;align-items:center;justify-content:space-between;border-bottom:1px solid var(--line)}
h1{font-size:1.5rem;line-height:1.25;margin:0}h2{font-size:1.125rem}p{max-width:40rem}
[role=group]{display:flex;max-width:100%;overflow-x:auto;border:1px solid var(--line)}
[role=group] button+button{border-inline-start:1px solid var(--line)}
button{font:inherit;color:inherit;background:none;border:0;border-radius:0;padding:.5rem 1rem;min-height:2.75rem;cursor:pointer}
button[aria-pressed=true]{background:var(--fg);color:var(--bg)}
ul{list-style:none;margin:0;padding:0;display:grid;border-block-start:1px solid var(--line);border-inline-start:1px solid var(--line);grid-template-columns:repeat(auto-fill,minmax(min(100%,18rem),1fr))}
li a{display:grid;grid-template-columns:minmax(0,1fr);gap:.75rem;align-content:start;height:100%;box-sizing:border-box;padding:.75rem;border-inline-end:1px solid var(--line);border-block-end:1px solid var(--line);color:inherit;text-decoration:none}
li a:hover{box-shadow:inset 0 0 0 1px var(--accent)}
li img{display:block;width:100%;height:auto;aspect-ratio:4/3}
.name{display:block;font-size:1.125rem;text-decoration:underline;text-underline-offset:.2em}
.purpose{display:block}
@media (max-width:40rem){li a{display:flex;flex-wrap:wrap;align-items:flex-start}li img{flex:1 1 6rem;width:6rem}li a>span{flex:100 1 11rem;min-width:0}}
:focus-visible{outline:3px solid var(--accent);outline-offset:-3px}
span[lang]{display:block}
#language-label{font-size:.875rem}
#language-label span[lang]{display:inline}#language-label span[lang]+span[lang]::before{content:" / "}
${LANGUAGE_STYLE}
[data-lang] #language-label span[lang]::before{content:none}
`.trim();

/** 🈯️ Sets `data-lang` and `lang` from the choice the shell stores, else from the platform; without either nothing is set. */
const SITE_LANGUAGE_SCRIPT = `var d=document.documentElement,KEY="semio.os.config",LOG="os.config.ui-preferences",LOCALES=${JSON.stringify(LOCALES)};
function config(){try{var c=JSON.parse(localStorage.getItem(KEY));if(c&&c.version===1&&c.preferences&&c.dockLayouts&&c.dockUi&&c.windowPanes)return c}catch(e){}return{version:1,preferences:{},dockLayouts:{apps:{}},dockUi:{apps:{}},windowPanes:{apps:{}}}}
function log(c){try{var g=JSON.parse(c.preferences[LOG]);if(g&&g.version===1&&Array.isArray(g.events))return g}catch(e){}return{version:1,events:[]}}
function stored(){var found=null;try{log(config()).events.forEach(function(e){if(e&&e.mutation==="setLocale")found=e.locale})}catch(e){}return LOCALES.indexOf(found)>=0?found:null}
function platform(){var list=navigator.languages||[navigator.language];for(var i=0;i<list.length;i++){var tag=String(list[i]).toLowerCase().split(/[-_]/)[0];if(LOCALES.indexOf(tag)>=0)return tag}return null}
function apply(locale){if(locale){d.setAttribute("data-lang",locale);d.lang=locale}}`;

/** 🧠️ The start page's only behaviour: preselects the stored or the platform language, keeps an explicit choice in the shell's
 * own preference log and follows a `?plugin=` address to the editor's page. No language is assumed: without one, both are shown. */
export const SITE_START_SCRIPT = `(function(){
${SITE_LANGUAGE_SCRIPT}
var site=JSON.parse(document.getElementById("semio-site-page").textContent);
var query=new URLSearchParams(location.search),wanted=query.get("plugin");
if(wanted&&site.editors.indexOf(wanted)>=0){query.delete("plugin");var rest=query.toString();location.replace("/"+wanted+"/"+(rest?"?"+rest:""));return}
var buttons=document.querySelectorAll("button[data-locale]"),description=document.querySelector('meta[name="description"]');
var support=(${browserSupportV1.toString()})(window),notice=support==="full"?null:document.getElementById("support-"+support);
if(notice){notice.setAttribute("role",support==="none"?"alert":"status");notice.hidden=false}
function show(locale){apply(locale);if(locale){document.title=site.title[locale];description.content=site.description[locale]}
for(var i=0;i<buttons.length;i++)buttons[i].setAttribute("aria-pressed",String(buttons[i].getAttribute("data-locale")===locale))}
function choose(locale){try{var c=config(),g=log(c);g.events.push({mutation:"setLocale",locale:locale});c.preferences[LOG]=JSON.stringify(g);localStorage.setItem(KEY,JSON.stringify(c))}catch(e){}show(locale)}
for(var i=0;i<buttons.length;i++)buttons[i].addEventListener("click",function(event){choose(event.currentTarget.getAttribute("data-locale"))});
show(stored()||platform());
})();`;

/** ⏳️ Localizes startup and offers recovery if the editor bundle fails before it takes over. */
const SITE_EDITOR_SCRIPT = `(function(){
${SITE_LANGUAGE_SCRIPT}
var page=JSON.parse(document.getElementById("semio-site-page").textContent),locale=stored()||platform();
apply(locale);if(locale){document.title=page.title[locale];document.querySelector('meta[name="description"]').content=page.description[locale]}
function stopped(){
  var loading=document.querySelector("#root [data-site-loading]"),failure=document.querySelector("#root [data-site-startup-failure]");
  if(!loading||!failure||!failure.hidden||document.getElementById("semio-loader")||d.getAttribute("data-semio-browser-support")==="none")return;
  loading.hidden=true;
  failure.hidden=false;
}
window.addEventListener("unhandledrejection",stopped);
window.addEventListener("error",function(event){
  var source=event.target;
  if(source===window||source instanceof HTMLScriptElement&&(source.getAttribute("src")==="/semio-boot.js"||source.type==="module"&&source.src))stopped();
},true);
document.querySelector("[data-site-startup-failure] button").addEventListener("click",function(){location.reload()});
})();`;

/** 🚥️ Activates editor modules after the compatibility notice and host boot script have checked the browser. */
const SITE_EDITOR_MODULES_SCRIPT = `(function(){
if(document.documentElement.getAttribute("data-semio-browser-support")==="none")return;
var waiting=document.querySelectorAll("template[data-site-editor-module]");
for(var i=0;i<waiting.length;i++){
  var template=waiting[i],original=template.content.firstElementChild,next=document.createElement(original.localName);
  for(var j=0;j<original.attributes.length;j++){var attr=original.attributes[j];next.setAttribute(attr.name,attr.value)}
  if(next.localName==="script"&&!next.hasAttribute("async"))next.async=false;
  template.replaceWith(next);
}
})();`;

const sized = (text: SiteTextsV1, bytes: number): string => {
  const megabytes = String(Math.round(bytes / 1_000_000));
  return megabytes === "0" ? "" : spans({ en: text.en.replace("{size}", megabytes), de: text.de.replace("{size}", megabytes) });
};

const bootHead = (): string => semioHostBootHeadTags().map((tag) => (tag.tag === "style" ? `<style>${tag.children}</style>` : `<script>${tag.children}</script>`)).join("\n");

/** 🚪️ The start page: every editor as a link with its picture, name and purpose, and the language choice.
 * A site with one editor serves it only as the answer to an unknown address. */
export function renderStartPageV1(site: PlaygroundSiteV1, options: Readonly<{ notFound?: boolean; fontPath?: string; firstOpeningBytes?: number }> = {}): string {
  const font = options.fontPath === undefined ? "" : `@font-face{font-family:Anta;src:url("/${encodeURI(options.fontPath)}") format("woff2");font-display:swap}\n`;
  const size = sized(texts.firstOpening, options.firstOpeningBytes ?? 0);
  const cards = site.editors
    .map((editor) => `<li><a href="${siteEditorAddressV1(site.editors, editor.variant)}${editor.example ? `?example=${editor.example}` : ""}"${size ? ' aria-describedby="first-opening"' : ""}><img src="/${sitePicturePath(editor.variant)}" alt="" width="128" height="96"><span><span class="name">${spans(editor.name)}</span><span class="purpose">${spans(editor.purpose)}</span></span></a></li>`)
    .join("\n");
  const page = { locales: LOCALES, editors: site.editors.length === 1 ? [] : site.editors.map((editor) => editor.variant), title: site.title, description: site.purpose };
  return `<!doctype html>
<html>
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
${head(site.title, site.purpose, SITE_ICON_PATH)}
${bootHead()}
<style>${font}${START_STYLE}</style>
<noscript><style>body{visibility:visible!important}</style></noscript>
</head>
<body>
<header>
<h1>${spans(site.title)}</h1>
<div role="group" aria-labelledby="language-label">
<span id="language-label">${spans(texts.chooseLanguage)}</span>
${texts.locales.map((locale) => `<button type="button" lang="${locale.id}" data-locale="${locale.id}" aria-pressed="false">${locale.name}</button>`).join("\n")}
</div>
</header>
<main>
${options.notFound ? `<p role="alert">${spans(texts.notFound)}</p>\n` : ""}<p>${spans(site.purpose)}</p>
<h2 id="editors-label">${spans(texts.editors)}</h2>
${size ? `<p id="first-opening">${size}</p>\n` : ""}<p id="support-none" hidden>${spans(UNSUPPORTED_BROWSER_TEXTS_V1)}</p>
<p id="support-unsaved" hidden>${spans(texts.unsaved)}</p>
<nav aria-labelledby="editors-label">
<ul>
${cards}
</ul>
</nav>
<noscript><p>${spans(texts.noScript)}</p></noscript>
</main>
<script type="application/json" id="semio-site-page">${data(page)}</script>
<script>document.documentElement.dataset.semioStyled="ready";</script>
<script>${SITE_START_SCRIPT}</script>
</body>
</html>
`;
}

function prepareShellAssets(shell: string, base: string): string {
  return shell.replace(/<script\b[^>]*>[\s\S]*?<\/script\s*>|<link\b[^>]*>/giu, (tag) => {
    const end = tag.indexOf(">"), opening = tag.slice(0, end);
    const relocated = opening.replace(/\b(src|href)=(["'])(.*?)\2/giu, (match, attribute: string, quote: string, value: string) => {
      if (value.includes("\\") || /^(?:\/\/|[a-z][a-z0-9+.-]*:|#|\?)/iu.test(value)) return match;
      const relative = value.replace(/^(?:\.\/|\/)/u, "");
      const path = relative.startsWith("../") ? new URL(relative, "https://site.invalid/").pathname.slice(1) : relative;
      return attribute + "=" + quote + base + path + quote;
    }) + tag.slice(end);
    const module = /^<script\b/iu.test(opening) && /\stype=(["'])module\1/iu.test(opening) && /\ssrc=/iu.test(opening);
    const preload = /^<link\b/iu.test(opening) && /\srel=(["'])modulepreload\1/iu.test(opening);
    return module || preload ? `<template data-site-editor-module>${relocated}</template>` : relocated;
  });
}

/** 🚪️ One editor's page: the built shell page with its own title, description, icon and the declaration the entry reads.
 * The only editor of a site carries the site's title and offers no way to a start page. */
export function renderEditorPageV1(shellHtml: string, site: PlaygroundSiteV1, variant: string, options: Readonly<{ firstOpeningBytes?: number; assetBase?: string; assetRoutes?: readonly string[] }> = {}): string {
  const editor = site.editors.find((entry) => entry.variant === variant);
  if (!editor) throw new Error(`Unknown site editor: ${variant}`);
  if (!/<title>[^<]*<\/title>/u.test(shellHtml) || !shellHtml.includes("</head>")) throw new Error("Built shell page lacks a title or a head");
  const mount = /<div id="root">\s*<\/div>/u;
  if (!mount.test(shellHtml)) throw new Error("Built shell page lacks an empty mount point");
  const embedded: EmbeddedSiteV1 = { version: 1, current: variant, title: site.title, home: texts.home, switcher: texts.editors, recovery: { title: texts.stoppedTitle, message: texts.stopped, reload: texts.reload, back: texts.back }, editors: site.editors.map(({ variant, name, purpose, example, documentExample }) => ({ variant, name, purpose, ...(example === undefined ? {} : { example }), ...(documentExample === undefined ? {} : { documentExample }) })) };
  const single = site.editors.length === 1, title = single ? site.title : editorTitle(editor.name, site.title), size = sized(texts.firstVisit, options.firstOpeningBytes ?? 0);
  const recovery = `<main data-site-startup-failure hidden><h1>${spans(texts.stoppedTitle)}</h1><p role="alert">${spans(texts.stopped)}</p><button type="button">${spans(texts.reload)}</button>${single ? "" : `<a href="/">${spans(texts.back)}</a>`}</main>`;
  const loading = `<div id="root"><style>html:not([data-semio-styled]) body{visibility:visible}#root>main:not([hidden]){display:flex;flex-direction:column;gap:.75rem;align-items:center;justify-content:center;box-sizing:border-box;min-height:100%;padding:1rem;text-align:center;font-family:system-ui,sans-serif}[data-site-loading] img{display:block;width:min(22rem,65vw,42vh);height:auto}#root>main p{margin:0}#root>main a,#root>main button{color:inherit;font:inherit;padding:.5rem}:where(#root>main) span[lang]{display:block}${LANGUAGE_STYLE}</style><main data-site-loading><img src="/${sitePicturePath(variant)}" alt="" width="128" height="96" decoding="async"><h1>${spans(editor.name)}</h1><p role="status">${spans(texts.loading)}</p><noscript><style>[data-site-loading] [role=status]{display:none}</style><p>${spans(texts.noScript)}</p></noscript>${size ? `<p>${size}</p>` : ""}${single ? "" : `<p><a href="/">${spans(texts.home)}</a></p>`}</main>${recovery}</div>`;
  const script = `<script type="application/json" id="semio-site-page">${data({ title, description: editor.purpose })}</script>\n<script>${SITE_EDITOR_SCRIPT}</script>`;
  const base = options.assetBase ?? "/";
  const routes = options.assetRoutes ? `\n<meta name="${RUNTIME_ASSET_ROUTES_META}" content="${escape(data(options.assetRoutes))}">` : "";
  return prepareShellAssets(shellHtml, base)
    .replace(mount, () => `${loading}\n${script}`)
    .replace(/(<html\b[^>]*?)\s+lang="[^"]*"/u, "$1")
    .replace(/[ \t]*<link\b[^>]*\brel="(?:alternate )?icon"[^>]*>\n?/gu, "")
    .replace(/<meta\b[^>]*\bname="description"[^>]*>\n?/gu, "")
    .replace(/<title>[^<]*<\/title>/u, () => `${head(title, editor.purpose, sitePicturePath(variant))}\n<meta name="${RUNTIME_BASE_META}" content="${escape(base)}">${routes}`)
    .replace("</head>", () => `<script type="application/json" id="${SITE_ELEMENT_ID}">${data(embedded)}</script>\n<script>${unsupportedBrowserScriptV1()}</script>\n</head>`)
    .replace("</body>", () => `<script>${SITE_EDITOR_MODULES_SCRIPT}</script>\n</body>`);
}
