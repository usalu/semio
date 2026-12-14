import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { admitCargoEffectiveCompilerFlagsV1, readCargoCompilerConfigurationV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🟦️.ts";

test("selected target flags retain authored provenance at compiler ingress", () => {
  const flags = ["-Z", "share-generics=yes"];
  expect(() => admitCargoEffectiveCompilerFlagsV1(flags, "rustc", "wasm32-wasip2", flags, false)).not.toThrow();
  for (const [receiver, target, authored, override] of [["rustc", "aarch64-apple-darwin", flags, false], ["rustdoc", "wasm32-wasip2", flags, false], ["rustc", "wasm32-wasip2", [], false], ["rustc", "wasm32-wasip2", flags, true]] as const) expect(() => admitCargoEffectiveCompilerFlagsV1(flags, receiver, target, authored, override)).toThrow();
  expect(() => readCargoCompilerConfigurationV1(JSON.stringify({build:{rustflags:flags}}))).toThrow();
  const source = readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts", "utf8");
  expect(source).toContain('admitCargoEffectiveCompilerFlagsV1(compilerFlags,"rustc",host,rustSources[0]?.rustflags,');
  expect(source).toContain('admitCargoEffectiveCompilerFlagsV1(rustdocFlags,"rustdoc",host,rustdocSources[0]?.rustdocflags,');
});
