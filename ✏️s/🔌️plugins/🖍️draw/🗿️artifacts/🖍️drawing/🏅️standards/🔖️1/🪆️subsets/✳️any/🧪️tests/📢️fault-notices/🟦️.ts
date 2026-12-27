/** 📢️ Every refusal of the drawing guest has a code, every code a notice, every notice both languages (design §20.12).
 * The form for a new refusal is stated in `🧬️schema/📢️fault-notices`. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { validateFaultNotices, type FaultNoticeDefinition } from "../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🔁️host-effects-choices-and-fault-notices/🟦️.ts";
import { faultNoticeReport, rustMountedSources, rustStringValue } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧬️schema/📋️orchestration/📢️fault-notices/🟦️.ts";
import { rustLex } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧬️schema/📋️orchestration/🦀️rust-tokens/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../../../../../..");
const plugin = "✏️s/🔌️plugins/🖍️draw";
const report = faultNoticeReport(root, plugin);
const rows = report.declarations.flatMap((declaration) => declaration.notices ?? []);
const notices = [...new Map(rows.map((row) => [row.code, row])).values()];
const declared = new Set(notices.map((notice) => notice.code));
const areas = new Set(notices.map((notice) => notice.code.split(".")[1]!));

/** 🔎️ Every string literal of the compiled guest sources, the notice table and the tests aside. */
function literals(): readonly { readonly path: string; readonly value: string }[] {
  const found: { path: string; value: string }[] = [];
  const mounted = rustMountedSources(root, plugin)!;
  for (const path of new Bun.Glob("**/*.rs").scanSync({ cwd: resolve(root, plugin), dot: true })) {
    if (/(^|\/)(target|🧪️tests|📢️fault-notices)\//u.test(path) || !mounted.has(`${plugin}/${path}`)) continue;
    for (const token of rustLex(readFileSync(resolve(root, plugin, path), "utf8"))) if (token.kind === "literal" && token.text.startsWith('"')) found.push({ path, value: rustStringValue(token.text) });
  }
  return found;
}

describe("drawing fault notices", () => {
  test("tells every notice in English and German", () => {
    expect(notices.length).toBeGreaterThan(100);
    for (const { code, en, de } of notices) {
      expect(en.trim(), `${code} lacks English`).not.toBe("");
      expect(de.trim(), `${code} lacks German`).not.toBe("");
      expect(de, `${code} has one language twice`).not.toBe(en);
    }
    expect(validateFaultNotices(notices.map(({ code, en, de }): FaultNoticeDefinition => ({ code, label: { native: { en, de }, reuse: { en, de } } })))).toEqual([]);
  });

  test("passes the repository fault notice gate for the whole plugin, the committed descriptor aside", () => {
    expect(report.diagnostics.filter((diagnostic) => !diagnostic.detail.startsWith("faultNoticeDescriptor")).map((diagnostic) => `${diagnostic.path}: ${diagnostic.detail}`)).toEqual([]);
  });

  test("raises every literal refusal under a declared code", () => {
    const bare = report.sites.filter((site) => site.via === "faultFrom" && site.text !== null && !declared.has(site.text));
    expect(bare.map((site) => `${site.path}: ${site.text}`)).toEqual([]);
  });

  test("declares every refusal identifier the guest writes", () => {
    const missing = literals().filter(({ value }) => /^drawing\.[a-z-]+\.[a-z0-9-]+$/u.test(value) && !/\.v\d+$/u.test(value) && areas.has(value.split(".")[1]!) && !declared.has(value));
    expect(missing).toEqual([]);
  });

  test("writes no refusal as a two language sentence", () => {
    const sentences = literals().filter(({ path, value }) => !/terminology|manifest/u.test(path) && /^\p{Lu}.{6,} \/ \p{Lu}.{6,}$/u.test(value));
    expect(sentences).toEqual([]);
  });
});
