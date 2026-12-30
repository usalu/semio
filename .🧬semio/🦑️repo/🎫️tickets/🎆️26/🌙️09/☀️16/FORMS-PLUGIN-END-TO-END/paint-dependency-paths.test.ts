/** 🧪 Verifies that paint declares owned, available local Cargo dependencies. */
import { expect, test } from "bun:test";
import toml from "@iarna/toml";
import { dirname, resolve } from "node:path";

const manifest = "🧰️framework/🔨️modules/🗺️surface/🎨️paint/📦️packages/🦀️rust/Cargo.toml";

test("the paint package only refers to existing local Cargo manifests", async () => {
  const document = toml.parse(await Bun.file(manifest).text());
  const sections = [document, ...Object.values(document.target ?? {})] as Record<string,unknown>[];
  const dependencies = sections.flatMap(section =>
    ["dependencies", "dev-dependencies", "build-dependencies"].flatMap(kind =>
      Object.values((section[kind] ?? {}) as Record<string,unknown>)));
  const paths = dependencies.flatMap(spec =>
    typeof spec === "object" && spec !== null && "path" in spec && typeof spec.path === "string" ? [spec.path] : []);
  expect(paths.length).toBeGreaterThan(8);
  const missing = (await Promise.all(paths.map(async path =>
    await Bun.file(resolve(dirname(manifest),path,"Cargo.toml")).exists() ? undefined : path))).filter(Boolean);
  expect(missing).toEqual([]);
});
