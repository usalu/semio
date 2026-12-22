/** 📢️ Every refusal a person can meet in the raster apps has an EN and DE notice: each refusal identifier the raster guest
 * sources write is declared by `🧬️schema/📢️fault-notices`, or classified in the fixture as internal or as no fault at all.
 * Oracles: Ajv judges the declared table against the manifest schema, i18next fills the resolved notices. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import i18next from "i18next";
import { semioSchemaAjvV1 } from "@semio-tech/schema-ts/oracles/validator";
import { toolRunSchema } from "@semio-tech/framework-tool-run-ts/testing/fixtures";
import { faultNotice } from "@semio-tech/framework-kernel/notice-labels";
import fixture from "../🧫️fixtures/📢️fault-notices/🔣️.json";
import { refusalNoticeCode, validateFaultNotices, type FaultNoticeDefinition } from "../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🔁️host-effects-choices-and-fault-notices/🟦️.ts";
import { faultNoticeReport, rustStringValue } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧬️schema/📋️orchestration/📢️fault-notices/🟦️.ts";
import { rustLex } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧬️schema/📋️orchestration/🦀️rust-tokens/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../../../../../..");
const plugin = "✏️s/🔌️plugins/🖨️raster";
const report = faultNoticeReport(root, plugin);
const tables = report.declarations.map((declaration) => (declaration.notices ?? []).map(({ code, en, de }): FaultNoticeDefinition => ({ code, label: { native: { en, de }, reuse: { en, de } } })));
const notices = tables[0]!;
const declared = new Set(notices.map((notice) => notice.code));
const internal = new Set<string>(fixture.internal);
const notFault = new Set<string>(fixture.notFault);

/** 🔎️ Every raster refusal identifier the guest sources write, table row keys aside. */
function identifiers(): Map<string, string> {
  const found = new Map<string, string>();
  for (const path of new Bun.Glob("**/*.rs").scanSync({ cwd: resolve(root, plugin), dot: true })) {
    if (/(^|\/)(target|🧪️tests|📢️fault-notices)\//u.test(path)) continue;
    const tokens = rustLex(readFileSync(resolve(root, plugin, path), "utf8"));
    tokens.forEach((token, at) => {
      if (token.kind !== "literal" || !token.text.startsWith('"')) return;
      if (tokens[at + 1]?.text === "," && tokens.slice(at + 2, at + 7).some((next) => next.text === "LocalizedLabel")) return;
      const value = rustStringValue(token.text);
      if (/^(raster|mutation\.apply)[.-]/u.test(value) && refusalNoticeCode(value) !== null) found.set(value, path);
    });
  }
  return found;
}

const found = identifiers();
const isInternal = (value: string): boolean => internal.has(value) || fixture.internalPrefixes.some((prefix) => value.startsWith(prefix));
const isDeclared = (value: string): boolean => declared.has(value) || declared.has(refusalNoticeCode(value)!);

describe("📢️ raster fault notices", () => {
  test("both apps publish one valid table", () => {
    const ajv = semioSchemaAjvV1({ allErrors: true });
    ajv.addSchema(toolRunSchema);
    const valid = ajv.getSchema("https://json.schemas.assets.semio-tech.com/framework/manifest/schema.json#/$defs/FaultNoticeTable")!;
    expect(tables.length).toBe(2);
    expect(tables[1]).toEqual(notices);
    expect(validateFaultNotices(notices)).toEqual([]);
    expect(valid(notices)).toBe(true);
  });

  test("every refusal identifier has a notice or is classified", () => {
    const unclassified = [...found].filter(([value]) => !isDeclared(value) && !isInternal(value) && !notFault.has(value));
    expect(unclassified, "declare an EN/DE notice in 🧬️schema/📢️fault-notices, or classify the identifier in the fixture").toEqual([]);
  });

  test("the classification is current and never hides a declared refusal", () => {
    for (const value of [...internal, ...notFault]) expect([value, found.has(value), isDeclared(value)]).toEqual([value, true, false]);
  });

  test("every declared notice names a refusal the sources write", () => {
    const written = new Set([...found.keys()].map((value) => refusalNoticeCode(value)!));
    expect([...declared].filter((code) => !written.has(code) && code !== fixture.internalNotice)).toEqual([]);
  });

  test("an anonymous sentence refusal is a classified internal one", () => {
    const sentences = report.sites.filter((site) => site.code === null && !(site.text !== null && refusalNoticeCode(site.text) !== null)).map((site) => site.text);
    expect(sentences.filter((text) => !fixture.internalSentences.includes(text!))).toEqual([]);
  });

  test("the shell tells every carried refusal its sentence, and an internal one the generic notice", async () => {
    const oracle = i18next.createInstance();
    await oracle.init({ initAsync: false, showSupportNotice: false, lng: "en", keySeparator: false, nsSeparator: false, resources: Object.fromEntries((["en", "de"] as const).map((locale) => [locale, { translation: Object.fromEntries(notices.map((notice) => [notice.code, notice.label.native[locale]])) }])) });
    const cases = [...found.keys()].filter((value) => !notFault.has(value)).map((value) => [value, isDeclared(value) ? (declared.has(value) ? value : refusalNoticeCode(value)!) : fixture.internalNotice] as const);
    for (const [value, code] of cases) {
      for (const fault of [{ code: "app.message", message: value }, { code: "interactive-job.worker-continuation", message: `InvalidValue: ${value}` }]) {
        for (const locale of ["en", "de"] as const) expect(faultNotice(fault, notices, "native", locale), value).toEqual({ code, text: oracle.t(code, { lng: locale }) });
      }
    }
    for (const row of fixture.traces) expect(faultNotice(row.fault, notices, "native", row.locale as "en" | "de"), row.id).toEqual(row.expected);
  });

  test("a notice about a limit states the number the source enforces", () => {
    for (const limit of fixture.limits) {
      const expression = new RegExp(`const ${limit.constant}\\s*:\\s*\\w+\\s*=\\s*([0-9_ *-]+);`, "u").exec(readFileSync(resolve(root, limit.source), "utf8"))![1]!;
      const value = expression.split("-").map((term) => term.split("*").reduce((product, factor) => product * Number(factor.replaceAll("_", "")), 1)).reduce((left, right) => left - right);
      expect(value, limit.constant).toBe(limit.value);
      for (const code of limit.codes) {
        const notice = notices.find((candidate) => candidate.code === code)!;
        expect(notice.label.native.en, code).toContain(limit.en);
        expect(notice.label.native.de, code).toContain(limit.de);
      }
    }
  });
});
