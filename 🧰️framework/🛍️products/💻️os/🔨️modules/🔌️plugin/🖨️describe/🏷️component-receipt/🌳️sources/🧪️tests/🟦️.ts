/** 🌳️ Component source lists: the language-neutral vectors agree with the Python oracle, Ajv admits every encoded list and verdict, and a staged module directory is judged stale, current or unattested against a real tree on disk. */
import Ajv from "ajv";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, test } from "bun:test";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import vectors from "./🔣️.json" with { type: "json" };
import contractSchema from "../../🤝️host-guest-contract/🧬️schema/🔣️.json" with { type: "json" };
import { COMPONENT_RECEIPT_FILE, encodeComponentReceiptV1 } from "../../🧬️schema/🟦️.ts";
import { COMPONENT_SOURCES_FILE, componentSourceVerdictV1, componentSourceVerdictNoticeV1, componentSourceVerdictTextV1, componentSourcesV1, encodeComponentSourcesV1, liveSourceSha256V1, parseComponentSourcesV1, readComponentSourceVerdictV1, type ComponentSourceVerdictV1 } from "../🟦️.ts";
import type { ComponentReceiptV1 } from "@semio-tech/framework/component-receipt";

type Case = (typeof vectors.cases)[number];
const ajv = new Ajv({ strict: false, allErrors: true });
ajv.addSchema(schema, "sources");
const validSources = ajv.getSchema("sources#/$defs/ComponentSourcesV1")!;
const validVerdict = ajv.getSchema("sources#/$defs/ComponentSourceVerdictV1")!;
const oracle = (): { sourceTreeDigest: string; verdicts: { kind: string; reason?: string; changedCount?: number; paths?: string[]; contractPaths?: string[] }[] } => {
  const result = spawnSync(requireTestToolV1("python"), ["-I", fileURLToPath(new URL("./🐍️.py", import.meta.url))], { input: JSON.stringify({ vectors, contract: contractSchema.$defs.HostGuestContractV1.const }), encoding: "utf8" });
  if (result.status !== 0) throw new Error(result.stderr);
  return JSON.parse(result.stdout);
};
const receipt = (sourceTreeDigest: string): ComponentReceiptV1 => ({ schema: "semio.plugin.component-receipt/v1", pluginId: "demo", packageId: "semio:demo", profile: "release", target: "wasm32-wasip2", wasmSha256: "1".repeat(64), wasmBytes: 14056513, semanticDescriptorSha256: "2".repeat(64), toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)", sourceTreeDigest, provenanceSha256: "4".repeat(64) });
const project = (verdict: ComponentSourceVerdictV1): unknown => verdict.kind === "stale" ? { kind: "stale", changedCount: verdict.changedCount, paths: verdict.changed.map((change) => change.path), contractPaths: verdict.contractChanged } : verdict;

function stage(row: Case): { repo: string; module: string; done: () => void } {
  const root = mkdtempSync(join(tmpdir(), "component-sources-")), repo = join(root, "repo"), module = join(root, "module");
  const write = (path: string, text: string): void => { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, text); };
  for (const [path, text] of Object.entries(vectors.files)) write(join(repo, path), text);
  const sources = componentSourcesV1(Object.keys(vectors.files).map((path) => [path, liveSourceSha256V1(repo, path)!] as const));
  mkdirSync(module, { recursive: true });
  if (row.receipt !== "missing") write(join(module, COMPONENT_RECEIPT_FILE), encodeComponentReceiptV1(receipt(row.receipt === "other" ? "5".repeat(64) : sources.sourceTreeDigest)));
  if (row.sources === "bound") write(join(module, COMPONENT_SOURCES_FILE), encodeComponentSourcesV1(sources));
  if (row.sources === "corrupt") write(join(module, COMPONENT_SOURCES_FILE), encodeComponentSourcesV1(sources).replace(sources.rows[0]![1], "0".repeat(64)));
  for (const [path, text] of Object.entries(row.edits)) if (text === null) rmSync(join(repo, path)); else write(join(repo, path), text);
  return { repo, module, done: () => rmSync(root, { recursive: true, force: true }) };
}

describe("ComponentSourcesV1", () => {
  const python = oracle();

  test("the source tree digest equals the Python oracle's and the vectors'", () => {
    const sources = componentSourcesV1(Object.entries(vectors.files).map(([path, text]) => [path, new Bun.CryptoHasher("sha256").update(text).digest("hex")] as const));
    expect(sources.sourceTreeDigest).toBe(python.sourceTreeDigest);
    expect(sources.sourceTreeDigest).toBe(vectors.sourceTreeDigest);
    expect(validSources(JSON.parse(encodeComponentSourcesV1(sources))), JSON.stringify(validSources.errors)).toBe(true);
    expect(parseComponentSourcesV1(encodeComponentSourcesV1(sources))).toEqual(sources);
  });

  test("an absent Cargo probe is bound and its creation makes the source verdict stale", () => {
    const sources = componentSourcesV1([["Cargo.toml", "1".repeat(64)], [".cargo/config.toml", null]]);
    expect(validSources(JSON.parse(encodeComponentSourcesV1(sources))), JSON.stringify(validSources.errors)).toBe(true);
    expect(parseComponentSourcesV1(encodeComponentSourcesV1(sources))).toEqual(sources);
    const live = (path: string) => path === "Cargo.toml" ? "1".repeat(64) : null;
    expect(componentSourceVerdictV1(sources.sourceTreeDigest, sources, live)).toEqual({ kind: "current" });
    const changed = componentSourceVerdictV1(sources.sourceTreeDigest, sources, (path) => path === "Cargo.toml" ? "1".repeat(64) : "2".repeat(64));
    expect(changed.kind).toBe("stale");
    expect(validVerdict(changed), JSON.stringify(validVerdict.errors)).toBe(true);
    const root = mkdtempSync(join(tmpdir(), "component-probe-"));
    try {
      expect(liveSourceSha256V1(root, "probe")).toBeNull();
      writeFileSync(join(root, "parent"), "file");
      expect(liveSourceSha256V1(root, "parent/probe")).toBeUndefined();
      mkdirSync(join(root, "probe"));
      expect(liveSourceSha256V1(root, "probe")).toBeUndefined();
      expect(componentSourceVerdictV1(sources.sourceTreeDigest, sources, (path) => path === "Cargo.toml" ? "1".repeat(64) : liveSourceSha256V1(root, "probe")).kind).toBe("stale");
    } finally { rmSync(root, { recursive: true, force: true }); }
  });

  test("the retained Cargo config probe preserves absence and actual digests", () => {
    const path = ".cache/.cargo/config";
    const absent = componentSourcesV1([[path, null]]);
    const present = componentSourcesV1([[path, "a".repeat(64)]]);
    expect(validSources(JSON.parse(encodeComponentSourcesV1(absent))), JSON.stringify(validSources.errors)).toBe(true);
    expect(parseComponentSourcesV1(encodeComponentSourcesV1(absent)).rows).toEqual([[path, null]]);
    expect(present.sourceTreeDigest).not.toBe(absent.sourceTreeDigest);
    expect(componentSourceVerdictV1(absent.sourceTreeDigest, absent, () => "a".repeat(64)).kind).toBe("stale");
    expect(() => componentSourcesV1([[path, undefined as never]])).toThrow();
  });

  test("refuses a list that is reordered, duplicated or does not hash to its digest", () => {
    const sources = componentSourcesV1([["a/x.rs", "1".repeat(64)], ["b/y.rs", "2".repeat(64)]]);
    expect(() => parseComponentSourcesV1(JSON.stringify({ ...sources, rows: [...sources.rows].reverse() }) + "\n")).toThrow();
    expect(() => componentSourcesV1([["a/x.rs", "1".repeat(64)], ["a/x.rs", "2".repeat(64)]])).toThrow();
    expect(() => parseComponentSourcesV1(JSON.stringify({ ...sources, sourceTreeDigest: "9".repeat(64) }) + "\n")).toThrow();
    expect(() => componentSourcesV1([["/etc/passwd", "1".repeat(64)]])).toThrow();
    expect(() => componentSourcesV1([["a/../../x", "1".repeat(64)]])).toThrow();
  });

  vectors.cases.forEach((row, index) => test(`${row.id}: the staged module verdict matches the vectors, the Python oracle and the schema`, () => {
    const { repo, module, done } = stage(row);
    try {
      const verdict = readComponentSourceVerdictV1(module, repo);
      expect(validVerdict(verdict), JSON.stringify(validVerdict.errors)).toBe(true);
      expect(project(verdict)).toEqual(row.expected);
      expect(python.verdicts[index]).toEqual(row.expected);
      if (verdict.kind === "current") expect(componentSourceVerdictTextV1(verdict, "en")).toBeUndefined();
      else for (const language of ["en", "de"] as const) expect(componentSourceVerdictTextV1(verdict, language)).toBe(schemaText(verdict, language));
    } finally { done(); }
  }));

  test("a refusal notice is written in the chosen language, and in both when none is chosen", () => {
    const verdict: ComponentSourceVerdictV1 = { kind: "unattested", reason: "sources-missing" };
    expect(componentSourceVerdictNoticeV1(verdict, { SEMIO_LANGUAGE: "de" })).toBe(schemaText(verdict, "de"));
    expect(componentSourceVerdictNoticeV1(verdict, {})).toBe(`${schemaText(verdict, "en")} | ${schemaText(verdict, "de")}`);
  });
});

function schemaText(verdict: Exclude<ComponentSourceVerdictV1, { kind: "current" }>, language: "en" | "de"): string {
  const messages = schema.$defs.ComponentSourceTextsV1.const.messages;
  if (verdict.kind === "stale") return messages.stale[language].replace("{changedCount}", String(verdict.changedCount)).replace("{path}", verdict.changed[0]!.path);
  return messages[`unattested.${verdict.reason}`][language];
}
