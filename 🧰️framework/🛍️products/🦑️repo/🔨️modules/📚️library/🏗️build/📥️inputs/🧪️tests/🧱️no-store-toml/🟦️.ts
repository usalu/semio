/** 🧱️ Contract: the build graph reads Cargo manifests with the portable TOML parser, so a repository command starts while its dependency store is detached or removed (a dangling `node_modules` link no longer fails the first run that would repair it). */
import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {parseTomlV1} from "../../../../../../../../🔨️modules/⚙️runtime/🪶️portable/📄️toml/🟦️.ts";

const library = join(import.meta.dir, "..", "..", "..", "..");
const sources = [join("🏗️build", "📥️inputs", "🟨️.mjs"), join("⚡️caching", "📦️artifacts", "🧭️package-inventory", "🟦️.ts")];

test("no build-graph runtime source resolves @iarna/toml", () => {
  for (const source of sources) expect(readFileSync(join(library, source), "utf8"), source).not.toContain("@iarna/toml");
});

test("the portable parser reads a Cargo manifest like the independent parser", async () => {
  const manifest = join(library, "..", "..", "..", "..", "..", "Cargo.toml");
  const text = readFileSync(manifest, "utf8");
  const independent = (await import("@iarna/toml")).parse(text);
  expect(JSON.parse(JSON.stringify(parseTomlV1(text), (_k, v) => typeof v === "bigint" ? v.toString() : v))).toEqual(JSON.parse(JSON.stringify(independent)));
});
