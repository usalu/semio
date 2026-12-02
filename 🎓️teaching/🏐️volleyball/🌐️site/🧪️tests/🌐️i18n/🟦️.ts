/** 🌐️ Every string of the site exists in English and in German with the same placeholders; no language is a default; every key the source uses exists; the library's captions and labels are covered.
 * @see ./🥒️.feature
 * @see ../../🎯️targets/⚛️react/🔨️modules/🌐️i18n/🟦️.ts */
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { BUNDLES, LANGUAGES, LANGUAGE_NAMES, formatLength, inEveryLanguage, preferredLanguage, resolveLanguage, translator, type Key } from "../../🎯️targets/⚛️react/🔨️modules/🌐️i18n/🟦️.ts";

const react = resolve(import.meta.dirname, "../../🎯️targets/⚛️react");
const keys = Object.keys(BUNDLES.en) as Key[];
const placeholders = (text: string): string[] => [...text.matchAll(/\{(\w+)\}/gu)].map((match) => match[1]!).sort();
const sources = (directory: string): string[] => readdirSync(directory).flatMap((entry) => {
  const path = join(directory, entry);
  return statSync(path).isDirectory() ? (entry.includes("i18n") ? [] : sources(path)) : /\.(ts|tsx)$/u.test(entry) ? [path] : [];
});

describe("completeness", () => {
  it("offers English first, then German, and names each in its own language", () => {
    expect(LANGUAGES).toEqual(["en", "de"]);
    expect(LANGUAGE_NAMES).toEqual({ en: "English", de: "Deutsch" });
    expect(inEveryLanguage("brand.title").map((entry) => entry.language)).toEqual(["en", "de"]);
  });
  it("has exactly the same keys in both languages", () => {
    expect(Object.keys(BUNDLES.de).sort()).toEqual(Object.keys(BUNDLES.en).sort());
    expect(keys.length).toBeGreaterThan(250);
  });
  it.each(keys)("states %s with the same placeholders and without emptiness", (key) => {
    expect(BUNDLES.en[key].trim()).not.toBe("");
    expect(BUNDLES.de[key].trim()).not.toBe("");
    expect(placeholders(BUNDLES.de[key])).toEqual(placeholders(BUNDLES.en[key]));
  });
  it("translates every key but the cognates and patterns that read the same in both languages", () => {
    const same = keys.filter((key) => BUNDLES.en[key] === BUNDLES.de[key]).sort();
    expect(same).toEqual(["action.link", "board.zone", "brand.short", "discipline.beach", "family.block", "layout.3d", "layout.auto", "lessons.kind.beach", "nav.simulator", "role.L", "score.rotation", "score.rotationValue", "set.pipe", "settings.textSize.normal", "settings.theme.system", "setup.length.3", "setup.length.5", "setup.system", "setup.zoneRole", "sim.tabs", "systems.phase", "systems.rotation", "task.context", "transport.pause"]);
  });
});

describe("the source", () => {
  const files = sources(react);
  const text = files.map((file) => readFileSync(file, "utf8")).join("\n");
  it("only uses keys that exist", () => {
    const used = new Set([...text.matchAll(/\bt\(\s*"([a-zA-Z0-9._-]+)"/gu)].map((match) => match[1]!));
    expect(used.size).toBeGreaterThan(150);
    expect([...used].filter((key) => !(key in BUNDLES.en))).toEqual([]);
  });
  it("covers the families of keys built from a value", () => {
    const families: Readonly<Record<string, readonly string[]>> = {
      phase: ["receive", "serve", "base-defense", "attack", "transition"],
      role: ["S", "OPP", "OH1", "OH2", "MB1", "MB2", "L", "P1", "P2"],
      family: ["serve", "pass", "set", "attack", "block", "defense"],
      layout: ["auto", "3d", "2d", "split"],
      view: ["first-person", "third-person", "top", "side", "end-line", "broadcast", "orbit"],
      discipline: ["indoor", "beach"],
      "lessons.kind": ["role", "concept", "beach"],
      "settings.theme": ["system", "light", "dark"],
      "settings.motion": ["system", "reduced", "full"],
      "settings.contrast": ["system", "high"],
      "settings.textSize": ["normal", "large", "larger"],
      quality: ["perfect", "good", "poor"],
      reason: ["points", "set"],
      rally: ["serve", "receive", "set", "attack", "dig", "block", "landed-in", "landed-out", "point", "side-out", "rotated", "sides-switched", "set-won", "match-won"],
      "setup.length": ["1", "3", "5"],
    };
    for (const outcome of ["kill", "blocked", "dug", "error", "ace", "serve-error"]) expect(`outcome.${outcome}` in BUNDLES.en, outcome).toBe(true);
    for (const serve of ["serve-underhand", "serve-float", "serve-jump-float", "serve-topspin", "serve-jump-topspin", "serve-sky-ball"]) expect(`serve.${serve}` in BUNDLES.en, serve).toBe(true);
    for (const set of ["outside", "quick", "opposite", "pipe", "back-row"]) expect(`set.${set}` in BUNDLES.en, set).toBe(true);
    for (const side of ["Us", "Them"]) for (const edge of ["In", "Out"]) expect(`log.landed${edge}${side}` in BUNDLES.en, `${edge}${side}`).toBe(true);
    for (const [family, values] of Object.entries(families)) for (const value of values) expect(`${family}.${value}` in BUNDLES.en, `${family}.${value}`).toBe(true);
  });
  it("covers every caption, label, marker and guide key the site writes", () => {
    const written = [...text.matchAll(/(?:labelKey|key): "([a-zA-Z]+\.[a-zA-Z]+)"/gu)].map((match) => match[1]!).filter((key) => /^(caption|marker|arrow|guide)\./u.test(key));
    expect(written.length).toBeGreaterThanOrEqual(5);
    expect([...new Set(written)].filter((key) => !(key in BUNDLES.en))).toEqual([]);
  });
});

describe("the language is never assumed", () => {
  it("has none without a stored choice, even when the browser speaks a supported language", () => {
    expect(resolveLanguage(undefined, [])).toEqual({ language: undefined, source: "none" });
    expect(resolveLanguage("fr", ["fr-FR"])).toEqual({ language: undefined, source: "none" });
    expect(resolveLanguage(undefined, ["de-CH", "en"])).toEqual({ language: "de", source: "browser" });
    expect(resolveLanguage("en", ["de-CH"])).toEqual({ language: "en", source: "stored" });
  });
  it("suggests the first supported language of the browser's list", () => {
    expect(preferredLanguage(["fr", "de-AT", "en"])).toBe("de");
    expect(preferredLanguage(["fr"])).toBeUndefined();
  });
  it("fills placeholders, leaves unknown ones and reads an unknown key as itself", () => {
    const t = translator("en");
    expect(t("log.pointUs", { us: 3, them: 2 })).toBe("Point for us. Score 3:2.");
    expect(t("log.pointUs")).toContain("{us}");
    expect(t("caption.unknown.key")).toBe("caption.unknown.key");
    expect(translator("de")("log.pointThem", { us: 3, them: 4 })).toBe("Punkt für sie. Stand 3:4.");
  });
  it("writes lengths in the reader's unit and language", () => {
    expect(formatLength(2.43, "m", "en")).toBe("2.43 m");
    expect(formatLength(2.43, "m", "de")).toBe("2,43 m");
    expect(formatLength(2.43, "ft", "en")).toBe("7.97 ft");
    expect(formatLength(18, "ft", "de")).toBe("59,1 ft");
  });
});
