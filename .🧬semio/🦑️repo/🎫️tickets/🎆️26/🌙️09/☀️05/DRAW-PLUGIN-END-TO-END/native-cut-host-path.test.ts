import { expect, test } from "bun:test";
import { join } from "node:path";
import { nativeCutHostDirectoryV1 } from "./native-cut-host-path";

test("isolates compiler publication by source, manifest and mode", () => {
  const root = process.cwd(), backing = join(root, ".cache", "cut-compiler-test"), manifest = join(root, "Cargo.toml"), other = join(root, "other", "Cargo.toml");
  const a = nativeCutHostDirectoryV1(backing, manifest, "prototype", "a".repeat(64));
  expect(a).not.toBe(nativeCutHostDirectoryV1(backing, manifest, "prototype", "b".repeat(64)));
  expect(a).not.toBe(nativeCutHostDirectoryV1(backing, manifest, "release", "a".repeat(64)));
  expect(a).not.toBe(nativeCutHostDirectoryV1(backing, other, "prototype", "a".repeat(64)));
  expect(a).toContain(join("c", "a".repeat(64), "published"));
});

test("rejects malformed or relative publication data", () => {
  const root = process.cwd(), backing = join(root, ".cache", "cut-compiler-test"), manifest = join(root, "Cargo.toml");
  expect(() => nativeCutHostDirectoryV1(backing, manifest, "prototype", "bad")).toThrow();
  expect(() => nativeCutHostDirectoryV1(backing, "Cargo.toml", "prototype", "a".repeat(64))).toThrow();
  expect(() => nativeCutHostDirectoryV1("relative", manifest, "prototype", "a".repeat(64))).toThrow();
});
