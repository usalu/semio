import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { OwnedBuildPlugin } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";
import { readCmap, readTables, subsetFont, unicodeRange, woff2Of } from "./🔤️sfnt/🟦️.ts";

const COMPLETE = "😀️noto-emoji/🌐️complete/📖️regular/🗜️compressed.woff2";
const SOURCE = "🧰️framework/🔨️modules/🖼️assets/🔤️fonts/😀️noto-emoji/🌐️complete/📖️regular/🔤️outline.ttf";
const GLYPH = /[^\u0000-\u007F]/gu;

/** 🔎️ The code points beyond ASCII in `texts`: the glyphs any face of a stack may be asked for, of which the emoji face keeps those it maps (pictographs, arrows, technical and mathematical marks, keycaps) and the others are covered by the faces before it. */
export function fallbackCodePoints(texts: Iterable<string>): Set<number> {
  const found = new Set<number>();
  for (const text of texts) for (const [glyph] of text.matchAll(GLYPH)) found.add(glyph.codePointAt(0)!);
  return found;
}

const FACE = /@font-face\{[^}]*\}/gu;
const SOURCE_URL = /url\(["']?\/🖼️assets\/🔤️fonts\/([^)"']+)\/🗜️compressed\.woff2["']?\)/u;

/** 📐️ `css` with a `unicode-range` on every face of the shared font catalog that lacks one, taken from the code points the face's own outline file covers. Without it the browser, asked for a glyph the first face of a stack lacks (an arrow, an emoji), downloads every face down the stack to find out — three more fonts and three more relayouts of all text before the emoji face is even asked. The range is exactly the face's coverage, so no glyph changes its face.
 * @see https://developer.mozilla.org/en-US/docs/Web/CSS/@font-face/unicode-range */
export function withFontRanges(css: string, fontsRoot: string, skip: (family: string) => boolean = () => false): string {
  return css.replace(FACE, (face) => {
    const family = /font-family:\s*["']?([^;"']+)["']?/u.exec(face)?.[1];
    const directory = SOURCE_URL.exec(face)?.[1];
    if (family === undefined || directory === undefined || face.includes("unicode-range") || skip(family)) return face;
    const outline = resolve(fontsRoot, directory, "🔤️outline.ttf");
    if (!existsSync(outline)) return face;
    const covered = readCmap(readTables(new Uint8Array(readFileSync(outline))).get("cmap")!);
    return face.replace(/\}$/u, `;unicode-range:${unicodeRange(covered.keys())}}`);
  });
}

/** ✂️ Vite: the emoji face of the shared styling lists every glyph of Noto Emoji in one 478 kB file the first card preview makes the browser fetch after four other faces. A release bundle names the glyphs it actually carries — in its scripts, documents and styles, the course, the quizzes and the icon and shortcode catalogs alike — and ships a WOFF2 of those alone (about 80 kB for the course) in place of the complete file, rewriting the stylesheet's reference to it. A glyph the bundle does not carry falls back to the system's emoji face like any uncovered one.
 * @see ./🔤️sfnt/🟦️.ts — the subsetting
 * @see https://www.w3.org/TR/WOFF2/ */
export function courseEmojiSubsetVitePlugin(repoRoot: string): OwnedBuildPlugin {
  return {
    name: "architecture-course-emoji-subset",
    apply: "build",
    enforce: "post",
    generateBundle: {
      order: "post",
      handler(_options, bundle) {
        const fontsRoot = resolve(repoRoot, "🧰️framework/🔨️modules/🖼️assets/🔤️fonts");
        const items = Object.values(bundle) as { type: string; fileName: string; code?: string; source?: string | Uint8Array }[];
        const sheets = items.filter((item) => item.type === "asset" && typeof item.source === "string" && item.fileName.endsWith(".css") && item.source.includes("🖼️assets/🔤️fonts/"));
        if (sheets.length === 0) return;
        for (const sheet of sheets) sheet.source = withFontRanges(sheet.source as string, fontsRoot, (family) => /^Noto Emoji( \d+)?$/u.test(family));
        if (!sheets.some((sheet) => (sheet.source as string).includes(COMPLETE))) return;
        const texts = items.flatMap((item) => (item.type === "chunk" ? [item.code ?? ""] : typeof item.source === "string" ? [item.source] : []));
        const subset = subsetFont(new Uint8Array(readFileSync(resolve(repoRoot, SOURCE))), fallbackCodePoints(texts));
        const woff2 = woff2Of(subset);
        const range = unicodeRange(readCmap(readTables(subset).get("cmap")!).keys());
        const fileName = `assets/😀️-${createHash("sha256").update(woff2).digest("hex").slice(0, 8)}.woff2`;
        (bundle as Record<string, unknown>)[fileName] = { type: "asset", fileName, name: undefined, names: [], originalFileName: null, originalFileNames: [], needsCodeReference: false, source: woff2 };
        const reference = new RegExp(`/🖼️assets/🔤️fonts/${COMPLETE.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&")}`, "gu");
        for (const sheet of sheets) sheet.source = (sheet.source as string).replace(FACE, (face) => (face.includes("/🖼️assets/🔤️fonts/" + COMPLETE) ? face.replace(reference, `/${fileName}`).replace(/\}$/u, `;unicode-range:${range}}`) : face));
      },
    },
  };
}
