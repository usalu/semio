/** ♿️ There is no default language: a locale the shell has no texts in reads every language, never one of them picked for it. */
import { readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { hubActorConnectingTextV1 } from "../../🧱️elements/🏛️ShellHost/🪪️hub-actor/🟦️.ts";
import { surfaceSwitchBusyTextV1 } from "../../🧱️elements/🏛️ShellHost/🔀️surface-switch/🟦️.ts";
import { guestRecoveryTextV1 } from "../../🧱️elements/🏛️ShellHost/🚑️guest-recovery/🟦️.ts";
import { shellReportNoticeV1 } from "../../🧱️elements/🏛️ShellHost/🍞️transient-notice/🟦️.tsx";
import { documentTooLargeReasonV1 } from "../../🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts";
import { browserFaultBannerTextV1 } from "../../🎯️targets/🧊️wgpu/🌐️browser-host/🟦️.ts";
import { FakeWorker, transport } from "../📨️browser-frame-transport/🧰️transport-test-support/🟦️.ts";
import { videoRenderExportTextV1 } from "../../🧱️elements/🎥️VideoRenderHost/🟦️.ts";
import { historyAnnouncementV1 } from "../../🧱️elements/📢️announce/🟦️.ts";
import { resolveManifestLabel } from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🗺️manifest.ts";
import { faultSentenceV1 } from "../../🧱️elements/🛠️ShellHelpers/🗯️fault-sentences/🟦️.ts";
import { gpuUnavailableTextV1 } from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🎮️gpu-unavailable/🟦️.ts";
import { windowFaultTextV1 } from "../../🧱️elements/🏛️ShellHost/🩺️fault/🟦️.ts";
import { iconExportProgressText, iconExportText } from "../../🧱️elements/🖼️IconRenderHost/📤️export/🟦️.ts";
import regional from "./🧫️fixtures/🔣️regional-locales.json";

import { importReportV1 } from "../../🧱️elements/🛠️ShellHelpers/🎞️media-import/🧾️import-report/🟦️.ts";
import { identicalImportTextV1 } from "../../🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🛬️import-outcome/🟦️.ts";

const elements = resolve(__dirname, "../../🧱️elements");
const targets = resolve(__dirname, "../../🎯️targets");
const skipped = new Set(["node_modules", "📖️stories", "🧪️tests", "target", "🌐️World3dHost"]);

const sources = (directory: string): string[] =>
  readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    if (entry.isDirectory()) return skipped.has(entry.name) ? [] : sources(resolve(directory, entry.name));
    return /\.tsx?$/u.test(entry.name) && !/\.(test|story)\./u.test(entry.name) ? [resolve(directory, entry.name)] : [];
  });

/** 🔎️ A choice of text that asks only "is it German?" and gives everything else another language. A bare narrowing to the
 * shell's two locale codes (`? "de" : "en"`) is a typed contract's matter, not a text choice. */
const twoWayChoice = /(?:[Ll]ocale\w*(?:\.current)?|language)(?:\.toLowerCase\(\))?(?:\s*===\s*["']de["']|\.startsWith\(["']de["']\))/u;

/** 🕳️ A value, parameter or ternary that stands in one language when none is given, or maps everything else onto one. */
const oneLanguageFallback = /\?\?\s*["']en["']|\?\s*["']de["']\s*:\s*["']en["']|:\s*["']en["']\s*;|:\s*string\s*=\s*["']en["']|locale:\s*["']en["']\s*\}|NumberFormat\(["']en["']/u;

describe("no default language", () => {
  it("leaves no value that falls back to one language in the shell and its wgpu page host", () => {
    const roots = [elements, resolve(targets, "⚛️react"), resolve(targets, "🧊️wgpu/🌐️browser-host"), resolve(targets, "🧊️wgpu/🚚️browser-frame-transport")];
    const found = roots.flatMap(sources).flatMap((file) => readFileSync(file, "utf8").split("\n").filter((line) => oneLanguageFallback.test(line)).map((line) => `${file}: ${line.trim()}`));
    expect(found).toEqual([]);
  });

  it("starts no wgpu frame transport without an explicit language", () => {
    for (const locale of [undefined, "", "fr"]) expect(() => transport(new FakeWorker(), { locale })).toThrow(/explicit declared locale/u);
  });

  it("heads the wgpu fault banner in every language while the page states none", () => {
    const banner = (language: string | null) => browserFaultBannerTextV1(language, "code", "detail", undefined);
    for (const language of [null, "", "fr"]) {
      expect(banner(language)).toContain(banner("en"));
      expect(banner(language)).toContain(banner("de"));
    }
    expect(banner("en")).not.toBe(banner("de"));
  });

  it("leaves no German-or-else choice in the shell's elements", () => {
    const found = sources(elements).flatMap((file) => {
      const lines = readFileSync(file, "utf8").split("\n");
      return lines.filter((line, index) => twoWayChoice.test(line) && !/\?\s*"de"\s*:\s*"en"/u.test(line) && !/[=!]==\s*["']en["']/u.test(lines.slice(Math.max(0, index - 6), index + 2).join("\n"))).map((line) => `${file}: ${line.trim()}`);
    });
    expect(found).toEqual([]);
  });

  it("uses regional language and shows both import notices for an unknown locale", () => {
    for (const text of [(locale: string) => importReportV1([], 2, 1024, locale)!.text, (locale: string) => identicalImportTextV1("a", "b", locale)]) {
      expect(text("de-CH")).toBe(text("de"));
      expect(text("fr")).toBe(`${text("en")} | ${text("de")}`);
    }
  });

  it("writes each language's numbers in that language while the locale names none", () => {
    const reason = (locale: string) => documentTooLargeReasonV1({ part: "member", bytes: 262_400, maximumBytes: 262_144 }, locale);
    expect(reason("de")).toContain("256,25");
    expect(reason("de-CH")).toContain("256.25");
    for (const locale of ["fr", ""]) expect(reason(locale)).toBe(`${reason("en")} | ${reason("de")}`);
  });

  const texts: readonly (readonly [string, (locale: string) => string])[] = [
    ["hub actor", hubActorConnectingTextV1],
    ["surface switch", surfaceSwitchBusyTextV1],
    ["guest recovery", (locale) => guestRecoveryTextV1(locale).retry],
    ["report notice", (locale) => shellReportNoticeV1("model.ifc\none", locale)!.details.label],
    ["video export", (locale) => videoRenderExportTextV1("progress", locale, { completed: 1, total: 2 })],
    ["history announcement", (locale) => historyAnnouncementV1("undo", locale)!],
  ];

  for (const [name, text] of texts) {
    it(`${name}: a regional form reads its language, an unknown one reads both`, () => {
      expect(text("de-CH")).toBe(text("de"));
      expect(text("en-GB")).toBe(text("en"));
      expect(text("de")).not.toBe(text("en"));
      for (const locale of ["fr", ""]) expect(text(locale)).toBe(`${text("en")} | ${text("de")}`);
    });
  }
});

describe("regional locales", () => {
  const label = { native: { en: "Shapes", de: "Formen" }, reuse: { en: "Shapes", de: "Formen" } };
  const notice = { en: "Refused", de: "Abgelehnt" };
  const fault = { code: "x", origin: undefined, message: "diagnostic", notice };
  const resolvers: readonly (readonly [string, (locale: string) => string])[] = [
    ["manifest label", (locale) => resolveManifestLabel(label, "native", locale)],
    ["fault sentence", (locale) => faultSentenceV1("internal", locale)],
    ["graphics fault", (locale) => gpuUnavailableTextV1(locale).title],
    ["window fault", (locale) => windowFaultTextV1(fault, fault.message, locale)],
  ];

  for (const { locale, language } of regional) {
    it(`${locale} reads ${language ?? "no single language"}`, () => {
      if (language === null) {
        expect(["en", "de"]).not.toContain(new Intl.Locale(locale).language);
        for (const both of [resolveManifestLabel(label, "native", locale), faultSentenceV1("internal", locale), gpuUnavailableTextV1(locale).title]) expect(both).toMatch(/.+ [|/] .+/u);
        expect(() => iconExportText("done", locale)).toThrow();
        return;
      }
      expect(new Intl.Locale(locale).language).toBe(language);
      for (const [name, text] of resolvers) expect(text(locale), name).toBe(text(language));
      expect(iconExportText("done", locale)).toBe(iconExportText("done", language));
      expect(iconExportProgressText(1, 2, locale)).toBe(iconExportProgressText(1, 2, language));
    });
  }
});
