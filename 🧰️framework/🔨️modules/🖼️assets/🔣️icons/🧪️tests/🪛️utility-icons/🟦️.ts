import { expect, it } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import opentype from "opentype.js";
import { catalogSvgSources } from "../../🏗️builder/📽️projection/🟦️.ts";
import { COMPILER_FONT_FILES, COMPILER_FONTS_DIRECTORY } from "../../../../📚️compiler/🌍️world/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import emojiCases from "../../../../📚️compiler/😀️emoji/🧫️fixtures/🔣️.json";
import { declaredExtensionIcons, declaredUtilityIcons, mappedCodePoints } from "./🔎️declarations/🟦️.ts";

const workspace = resolve(import.meta.dirname, "../../../../../..");
const icons = resolve(import.meta.dirname, "../..");
const skipped = new Set(["node_modules", "target", ".git", ".cache", "🤖️generated", "🧪️tests"]);

function svgPaths(directory: string): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    if (entry.name === "🤖️generated" || entry.name === "🧪️tests") return [];
    const path = join(directory, entry.name);
    return entry.isDirectory() ? svgPaths(path) : entry.name.endsWith(".svg") ? [relative(icons, path).replaceAll("\\", "/")] : [];
  });
}

function sources(directory: string, accepts: (name: string) => boolean): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    if (skipped.has(entry.name)) return [];
    const path = join(directory, entry.name);
    return entry.isDirectory() ? sources(path, accepts) : entry.isFile() && accepts(path) ? [path] : [];
  });
}

const extensions = join(workspace, "✏️s/🔌️plugins/🌊️flow/🧩️extensions");
const emojiFont = join(icons, "../🔤️fonts/😀️noto-emoji/🌐️complete/📖️regular/🔤️outline.ttf");

const paintedFace = join(workspace, COMPILER_FONTS_DIRECTORY, COMPILER_FONT_FILES[4]);

function missingIcons(declared: { emoji: string[]; catalog: string[] }, face: string): string[] {
  const known = new Set<string>(catalogSvgSources(svgPaths(icons).sort()).map((source) => source.id));
  const mapped = mappedCodePoints(readFileSync(face));
  const drawable = (emoji: string): boolean => [...emoji].every((char) => /[\uFE0F\u200D\u20E3]/u.test(char) || mapped.has(char.codePointAt(0)!));
  return [...new Set([...declared.emoji.filter((emoji) => !drawable(emoji)), ...declared.catalog.filter((id) => !known.has(id))])].sort();
}

function extensionIcons(): { name: string; emoji: string[]; catalog: string[] }[] {
  return readdirSync(extensions, { withFileTypes: true }).filter((entry) => entry.isDirectory() && !skipped.has(entry.name)).map(({ name }) => {
    const files = sources(join(extensions, name), (path) => (path.endsWith(".rs") && !path.includes("📦️packages")) || path.replaceAll("\\", "/").endsWith("🏷️catalogue/🔣️.json"));
    const declared = files.map((path) => declaredExtensionIcons(readFileSync(path, "utf8")));
    return { name, emoji: declared.flatMap((row) => row.emoji), catalog: declared.flatMap((row) => row.catalog) };
  });
}

it("reads the same code points from an emoji face as opentype.js", () => {
  const file = readFileSync(emojiFont);
  const font = opentype.parse(file.buffer.slice(file.byteOffset, file.byteOffset + file.byteLength));
  const mapped = mappedCodePoints(file);
  for (let point = 0x20; point < 0x1fc00; point++) if (mapped.has(point) !== font.charToGlyphIndex(String.fromCodePoint(point)) > 0) expect({ point: point.toString(16), mapped: mapped.has(point) }).toBeUndefined();
  expect(mapped.size).toBeGreaterThan(1000);
});

it("reads extension icons from every declaration shape and reports the missing ones", () => {
  for (const sample of fixture.extensionCases) {
    const declared = declaredExtensionIcons(sample.source);
    expect(declared, sample.id).toEqual({ emoji: sample.emoji, catalog: sample.catalog });
    expect(missingIcons(declared, emojiFont), sample.id).toEqual(sample.missing);
  }
});

it("has a catalog icon or a Noto Emoji glyph behind every icon of every flow extension", () => {
  const rows = extensionIcons();
  expect(rows.length).toBeGreaterThanOrEqual(fixture.minimumExtensions);
  for (const row of rows) {
    expect(row.emoji.length + row.catalog.length, row.name).toBeGreaterThan(0);
    expect({ name: row.name, missing: missingIcons(row, emojiFont) }).toEqual({ name: row.name, missing: [] });
  }
});

/** 🎭️ The independent oracle of `📚️compiler/😀️emoji`: whether a face draws one grapheme as a whole, read with opentype.js from its cmap and GSUB ligatures. */
function composes(font: opentype.Font, cluster: string): boolean {
  const glyphs = [...cluster].filter((char) => char !== "\uFE0E" && char !== "\uFE0F").map((char) => font.charToGlyphIndex(char));
  if (!glyphs.length || glyphs.includes(0)) return false;
  if (glyphs.length === 1) return true;
  const [first, ...rest] = glyphs as [number, ...number[]];
  type Coverage = { glyphs?: number[]; ranges?: { start: number; end: number; index: number }[] };
  type Table = { coverage: Coverage; ligatureSets?: { ligGlyph: number; components: number[] }[][]; extension?: Table };
  const index = (coverage: Coverage) => coverage.glyphs?.indexOf(first) ?? coverage.ranges!.reduce((found, range) => (first >= range.start && first <= range.end ? range.index + first - range.start : found), -1);
  const lookups = (font.tables as { gsub?: { lookups: { subtables: Table[] }[] } }).gsub?.lookups ?? [];
  return lookups.some(({ subtables }) => subtables.map((table) => table.extension ?? table).some((table) => table.ligatureSets?.[index(table.coverage)]?.some(({ components }) => components.join() === rest.join())));
}

function parsedFace(path: string): opentype.Font {
  const file = readFileSync(path);
  return opentype.parse(file.buffer.slice(file.byteOffset, file.byteOffset + file.byteLength));
}

const graphemes = (text: string): string[] => [...new Intl.Segmenter().segment(text)].map((part) => part.segment);

/** 🌈️ The colour face is a bitmap face opentype.js cannot parse and has no ligatures: it draws one mapped code point. */
function faceChoice(colourPath: string, outlinePath: string): (cluster: string) => "colour" | "monochrome" | "placeholder" {
  const colour = mappedCodePoints(readFileSync(colourPath)), outline = parsedFace(outlinePath);
  return (cluster) => {
    const points = [...cluster].filter((char) => char !== "\uFE0F");
    return points.length === 1 && colour.has(points[0]!.codePointAt(0)!) ? "colour" : composes(outline, cluster) ? "monochrome" : "placeholder";
  };
}

it("chooses the face of every shared emoji case as opentype.js reads the faces", () => {
  const choose = faceChoice(join(workspace, emojiCases.colour), join(workspace, emojiCases.outline));
  for (const sample of emojiCases.cases) {
    expect(graphemes(sample.text), sample.id).toEqual(sample.clusters);
    expect(sample.clusters.map(choose), sample.id).toEqual(sample.faces);
  }
});

it("draws every emoji of every flow extension with the colour face or the outline face", () => {
  const choose = faceChoice(paintedFace, emojiFont);
  const rows = extensionIcons().map((row) => [row.name, row.emoji.flatMap(graphemes).filter((cluster) => choose(cluster) === "placeholder").join(" ")]);
  expect(rows.length).toBeGreaterThanOrEqual(fixture.minimumExtensions);
  expect(Object.fromEntries(rows.filter(([, missing]) => missing))).toEqual({});
});

it("reads utility icons from every declaration shape", () => {
  for (const sample of fixture.cases) expect(declaredUtilityIcons(sample.source), sample.id).toEqual(sample.icons);
});

it("has a catalog icon behind every utility of every plugin", () => {
  const known = new Set<string>(catalogSvgSources(svgPaths(icons).sort()).map((source) => source.id));
  const declared = sources(join(workspace, "✏️s"), (path) => path.endsWith(".rs")).flatMap((path) => declaredUtilityIcons(readFileSync(path, "utf8")).map((icon) => ({ icon, path: relative(workspace, path) })));
  expect(new Set(declared.map((row) => row.path)).size).toBeGreaterThanOrEqual(fixture.minimumDeclaringFiles);
  expect([...new Set(declared.filter((row) => !known.has(row.icon)).map((row) => row.icon))].sort()).toEqual([]);
});
