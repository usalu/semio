import { expect, test } from "bun:test";
import TOML from "@iarna/toml";
import { channelVersionDescriptorSourcesV1 } from "../🟦️.ts";
import corpus from "./descriptor-source.json" with { type: "json" };

const cases = corpus.cases as [string, "🦀️rust" | "🟦️typescript", boolean, "file" | null][];
const packages = cases.map(([ownerRel, lang]) => ({ ownerRel, lang, manifestPath: `${ownerRel}/Cargo.toml` }));
const manifests = new Map(cases.map(([owner, , component]) => [`${owner}/Cargo.toml`, component ? corpus.component : corpus.ordinary]));
const files = new Map(cases.map(([owner, , , kind]) => [`${owner}/🔣️.json`, kind]));
const source = {
  kind: (path: string) => files.get(path) ?? null,
  readText: (path: string) => manifests.get(path) ?? "{}",
};

test("the descriptor census discovers only regular published component outputs", () => {
  const expected = cases.filter(([owner, lang, component, kind]) => {
    const manifest = TOML.parse(component ? corpus.component : corpus.ordinary) as unknown as { package: { metadata?: { semio?: Record<string, unknown> } } };
    return lang === "🦀️rust" && owner.split("/").at(-1) === "🧩️component" && kind === "file" && manifest.package.metadata?.semio?.["component-kind"] === "plugin";
  }).map(([owner]) => `${owner}/🔣️.json`).sort();
  expect(expected).toEqual(corpus.expected);
  expect(channelVersionDescriptorSourcesV1(packages, source).map(row => row.path)).toEqual(expected);
});

test("an owned symlink is refused instead of being read", () => {
  expect(() => channelVersionDescriptorSourcesV1(packages, { ...source, kind: () => "symlink" })).toThrow("symlink");
});
