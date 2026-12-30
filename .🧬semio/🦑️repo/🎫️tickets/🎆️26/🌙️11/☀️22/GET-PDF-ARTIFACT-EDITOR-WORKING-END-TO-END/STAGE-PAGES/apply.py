"""🚚️ Applies the staged page head and browser notice edits. `apply.py stage <out>` writes patched copies for tests; `apply.py live` edits the tree."""
import json
import re
import sys
from pathlib import Path

from edit import swap

ROOT = next(parent for parent in Path(__file__).resolve().parents if (parent / "🧰️framework").is_dir())
UI = "🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/"
OS = "🧰️framework/🛍️products/💻️os/🔨️modules/"
PDF = "✏️s/🧑‍💻dev/🎭️variants/📘️stdio-pdf/"
FILES = {
    "html": UI + "🌐️site-html/🟦️.ts",
    "boot": UI + "🚀️boot-html/🟦️.ts",
    "host": OS + "🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts",
    "variant": PDF + "🏗️builder/🌐️vite/🟦️.ts",
    "notice": OS + "🧑‍💻dev/🚧️browser-support/🔣️.json",
    "notice-test": OS + "🧑‍💻dev/🚧️browser-support/🧪️tests/🟦️.test.ts",
    "fault": "🧰️framework/🔨️modules/🎭️actor/📮️shard-client/💓️heartbeat/🟦️.ts",
    "worker": OS + "🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🥾️worker-bootstrap-and-faults/🟦️.ts",
    "suite": "🧰️framework/🔨️modules/🖱️ui/🎨️styling/🧪️tests/🧪️playgroundflowwasmdevstubplugin/🟦️.ts",
}
PAIRS = {key: [] for key in FILES}


def change(key, old, new):
    PAIRS[key].append((old, new))


change("boot", '''/** 👁️ Reveals the play shell''', '''/** 🌗️ The page background per appearance, as the browser's own chrome shows it. */
export const SEMIO_HOST_CHROME_COLORS = { light: "#f7f3e3", dark: "#001117" } as const;

/** 🗣️ Sets `<html lang>` before first paint to the reader's choice: the last `setLocale` of the UI-preference log, else the
 * first browser language the document offers. Without a match the document keeps claiming no language.
 * @see https://www.w3.org/International/questions/qa-html-language-declarations */
export function semioHostBootLanguageScript(offered: readonly string[]): string {
  return `(function(){var offered=${JSON.stringify(offered)};var chosen=null;try{var c=JSON.parse(localStorage.getItem("semio.os.config")||"null");var l=c&&c.preferences&&c.preferences["os.config.ui-preferences"];var g=l?JSON.parse(l):null;if(g&&g.version===1&&g.events){for(var i=0;i<g.events.length;i++){var e=g.events[i];if(e&&e.mutation==="setLocale")chosen=e.locale||null}}}catch(e){}var tags=(chosen?[chosen]:[]).concat(navigator.languages||[navigator.language]);for(var j=0;j<tags.length;j++){var p=String(tags[j]||"").toLowerCase().split(/[-_]/)[0];if(offered.indexOf(p)>=0){document.documentElement.lang=p;return}}})();`;
}

/** 🖌️ Makes the browser chrome follow a stored appearance that differs from the system's. */
export const PLAYGROUND_PLAY_BOOT_CHROME_COLOR_SCRIPT = `(function(){var a=document.documentElement.dataset.uiAppearance;var c=${JSON.stringify(SEMIO_HOST_CHROME_COLORS)}[a];if(!c)return;var m=document.querySelectorAll('meta[name="theme-color"]');for(var i=0;i<m.length;i++)m[i].content=c})();`;

/** 👁️ Reveals the play shell''')

change("html", '''import { PLAYGROUND_PLAY_BOOT_REVEAL_SCRIPT, semioHostBootHeadTags }''', '''import { PLAYGROUND_PLAY_BOOT_CHROME_COLOR_SCRIPT, PLAYGROUND_PLAY_BOOT_REVEAL_SCRIPT, SEMIO_HOST_CHROME_COLORS, semioHostBootHeadTags, semioHostBootLanguageScript }''')
change("html", '''import { mkdirSync, writeFileSync, existsSync, readFileSync } from "node:fs";''', '''import { mkdirSync, writeFileSync, existsSync, readFileSync, copyFileSync } from "node:fs";''')
change("html", '''/** 🧬️ Full-document spec''', '''/** 🖼️ The picture link previews show: a repo-relative source file, published at the site root under `name`. */
export type SemioHostHtmlPreview = {
  readonly file: string;
  readonly name: string;
  readonly type: string;
  readonly width: number;
  readonly height: number;
  readonly alt: SemioHostHtmlTexts;
};

/** 🧬️ Full-document spec''')
change("html", '''declares no language of its own: `<html>` carries no `lang`, the title joins the languages, every other text marks
 * each part with its `lang`, and the app sets `lang` once it knows its reader's.''', '''declares no language of its own: `<html>` carries no `lang`, the title and the head texts join the languages, every
 * body text marks each part with its `lang`, and a head script sets `lang` to the reader's before first paint.''')
change("html", '''  readonly description?: SemioHostHtmlTexts;
  readonly entry: string;''', '''  readonly description?: SemioHostHtmlTexts;
  /** 🔗️ The absolute canonical address of the page, ending in `/`; link previews need it. */
  readonly url?: string;
  readonly preview?: SemioHostHtmlPreview;
  readonly entry: string;''')

html_path = ROOT / FILES["html"]
source = html_path.read_text(encoding="utf-8")
start = source.find("/** 🔎️ The description and link-preview tags")
end = source.find("/** 📝️ A text as markup")
if start >= 0 and end > start:
    change("html", source[start:end], '''/** 🧵️ A head text as one escaped string: the one string, or every language's distinct text joined. */
function semioHostJoinedText(texts: SemioHostHtmlTexts): string {
  return typeof texts === "string" ? semioHostEscapedText(texts) : semioHostTitleText(texts);
}

/** 🔎️ The description, canonical address and link-preview tags. A document may carry only one description, so several
 * languages share it.
 * @see https://html.spec.whatwg.org/multipage/semantics.html#meta-description @see https://ogp.me */
function semioHostShareHtml(spec: SemioHostHtmlSpec): string {
  if (!spec.description && !spec.url) return "";
  const meta = (key: "name" | "property", name: string, content: string | number) => `<meta ${key}="${name}" content="${content}" />`;
  const description = spec.description ? semioHostJoinedText(spec.description) : undefined;
  const tags = [
    ...(description === undefined ? [] : [meta("name", "description", description), meta("property", "og:description", description)]),
    meta("property", "og:title", semioHostJoinedText(spec.title)),
    meta("property", "og:type", "website"),
  ];
  if (spec.url) {
    const url = semioHostEscapedText(spec.url);
    tags.push(`<link rel="canonical" href="${url}" />`, meta("property", "og:url", url), meta("name", "twitter:card", spec.preview ? "summary_large_image" : "summary"));
    if (spec.preview) {
      const image = semioHostEscapedText(new URL(spec.preview.name, spec.url).href), alt = semioHostJoinedText(spec.preview.alt);
      tags.push(meta("property", "og:image", image), meta("property", "og:image:type", spec.preview.type), meta("property", "og:image:width", spec.preview.width), meta("property", "og:image:height", spec.preview.height), meta("property", "og:image:alt", alt), meta("name", "twitter:image", image), meta("name", "twitter:image:alt", alt));
    }
  }
  return tags.map((tag) => `\\n    ${tag}`).join("");
}

/** 🖼️ Publishes the preview picture beside the entry page. */
function semioHostPreviewVitePlugins(repoRoot: string, preview: SemioHostHtmlPreview | undefined): OwnedBuildPlugin[] {
  if (!preview) return [];
  let outDir = resolve(process.cwd(), "dist");
  let writeOutput = true;
  return [{
    name: "semio-host-preview",
    apply: "build",
    configResolved(config) {
      outDir = resolve(config.root, config.build.outDir);
      writeOutput = config.build.write !== false;
    },
    closeBundle() {
      if (!writeOutput) return;
      mkdirSync(outDir, { recursive: true });
      copyFileSync(resolve(repoRoot, preview.file), resolve(outDir, preview.name));
    },
  }];
}

''')
change("html", '''  const headTags = semioHostBootHeadTags()
    .map((tag) => (tag.tag === "style" ? `<style>${tag.children}</style>` : `<script>${tag.children}</script>`))
    .join("\\n    ");''', '''  const offered = typeof spec.title === "string" ? [] : [...new Set(spec.title.map((part) => part.lang))];
  const headTags = [
    ...Object.entries(SEMIO_HOST_CHROME_COLORS).map(([scheme, color]) => `<meta name="theme-color" media="(prefers-color-scheme: ${scheme})" content="${color}" />`),
    ...semioHostBootHeadTags().map((tag) => (tag.tag === "style" ? `<style>${tag.children}</style>` : `<script>${tag.children}</script>`)),
    ...(offered.length === 0 ? [] : [`<script>${semioHostBootLanguageScript(offered)}</script>`]),
    `<script>${PLAYGROUND_PLAY_BOOT_CHROME_COLOR_SCRIPT}</script>`,
  ].join("\\n    ");''')
change("html", '''${semioHostDescriptionHtml(spec)}''', '''${semioHostShareHtml(spec)}''')
change("html", '''    ...staticDeployMarkerVitePlugins(spec.cnameHost),
    {
      name: "semio-host-html",''', '''    ...staticDeployMarkerVitePlugins(spec.cnameHost),
    ...semioHostPreviewVitePlugins(repoRoot, spec.preview),
    {
      name: "semio-host-html",''')

change("host", '''readonly page?: Pick<SemioHostHtmlSpec, "title" | "description" | "noscript" | "loading">;''', '''readonly page?: Pick<SemioHostHtmlSpec, "title" | "description" | "noscript" | "loading" | "url" | "preview">;''')

variant_path = ROOT / FILES["variant"]
source = variant_path.read_text(encoding="utf-8")
start = source.find("  page: {\n")
end = source.find("  browserEntry: \"/@fs/\"")
if start >= 0 and end > start:
    change("variant", source[start:end], "  page,\n")
change("variant", '''with {type: "json"};
''', '''with {type: "json"};
import page from "../📰️page/🔣️.json" with {type: "json"};
''')

change("notice", "Please open the page in a current version of Chrome or Edge.", "Please open the page in Chrome 137, Edge 137, Firefox 153, Safari 27 or a newer version of one of them.")
change("notice", "Bitte öffne die Seite in einer aktuellen Version von Chrome oder Edge.", "Bitte öffne die Seite in Chrome 137, Edge 137, Firefox 153, Safari 27 oder einer neueren Version davon.")
change("fault", "Chromium-based browsers ship it on by default; Firefox needs javascript.options.wasm_js_promise_integration in about:config, Node.js needs --experimental-wasm-jspi, and headless Chromium needs --enable-features=WebAssemblyJavaScriptPromiseIntegration.", "Use Chrome 137, Edge 137, Firefox 153, Safari 27 or newer; Node.js needs --experimental-wasm-jspi.")
change("fault", "Chromium-basierte Browser liefern sie standardmäßig aus; Firefox benötigt javascript.options.wasm_js_promise_integration in about:config, Node.js --experimental-wasm-jspi und headless Chromium --enable-features=WebAssemblyJavaScriptPromiseIntegration.", "Nutze Chrome 137, Edge 137, Firefox 153, Safari 27 oder neuer; Node.js benötigt --experimental-wasm-jspi.")
change("worker", "Chrome/Edge/Chromium-based browsers ship JSPI on by default; Firefox needs the javascript.options.wasm_js_promise_integration flag in about:config; Node.js needs --experimental-wasm-jspi.", "Use Chrome 137, Edge 137, Firefox 153, Safari 27 or newer; Node.js needs --experimental-wasm-jspi.")

change("notice-test", '''  it("speaks the reader's language''', '''  it("names every browser that passes the feature check, in each language and in the fault text, and no flag", () => {
    for (const text of [texts.body.en, texts.body.de, SHARD_JSPI_FAULT_TEXT.en, SHARD_JSPI_FAULT_TEXT.de]) {
      for (const browser of ["Chrome 137", "Edge 137", "Firefox 153", "Safari 27"]) expect(text).toContain(browser);
      expect(text).not.toMatch(/about:config|javascript\\.options/u);
    }
  });

  it("speaks the reader's language''')
change("notice-test", '''import texts from "../🔣️.json" with { type: "json" };
''', '''import texts from "../🔣️.json" with { type: "json" };
import { SHARD_JSPI_FAULT_TEXT } from "@semio-tech/framework/actor/shard-client/heartbeat";
''')

change("suite", '''      expect([...html.matchAll(/<(?:script|style)[\\s>]/gu)]).toHaveLength([...semioHostHtmlString({ title: "Semio App", entry: "/js/index.tsx" }).matchAll(/<(?:script|style)[\\s>]/gu)].length);''', '''      expect([...html.matchAll(/<(?:script|style)[\\s>]/gu)]).toHaveLength([...semioHostHtmlString({ title: "Semio App", entry: "/js/index.tsx" }).matchAll(/<(?:script|style)[\\s>]/gu)].length + 1);''')
change("suite", '''    it("names one shared title once and marks each description with its language", () => {''', '''    it("names one shared title once and joins the languages into the one description", () => {''')
change("suite", '''      expect(html).toContain('<meta name="description" lang="en" content="Notes &amp; more" />');
      expect(html).toContain('<meta name="description" lang="de" content="Notizen" />');''', '''      expect(html.match(/name="description"/gu)).toHaveLength(1);
      expect(html).toContain('<meta name="description" content="Notes &amp; more · Notizen" />');''')


def patched(key):
    text = (ROOT / FILES[key]).read_text(encoding="utf-8")
    for old, new in PAIRS[key]:
        text = swap(text, old, new, key)
    return text


if __name__ == "__main__":
    results = {key: patched(key) for key in FILES}
    if sys.argv[1] == "live":
        for key, text in results.items():
            (ROOT / FILES[key]).write_text(text, encoding="utf-8")
    else:
        out = Path(sys.argv[2])
        out.mkdir(parents=True, exist_ok=True)
        boot = (out / "boot.ts").resolve()
        results["html"] = results["html"].replace('"../🚀️boot-html/🟦️.ts"', json.dumps(str(boot), ensure_ascii=False))
        for relative in ('"../../../../🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts"', '"../🔖️favicon/🟦️.ts"'):
            target = json.dumps(str((ROOT / UI / "🌐️site-html" / relative.strip('"')).resolve()), ensure_ascii=False)
            results["html"] = results["html"].replace(relative, target)
            results["boot"] = results["boot"].replace(relative, target)
        for key, text in results.items():
            (out / (key + (".json" if key == "notice" else ".ts"))).write_text(text, encoding="utf-8")
    print(f"{sys.argv[1]}: {len(results)} files")
