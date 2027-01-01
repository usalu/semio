import { expect, test } from "bun:test";

test("the cold and successor reviews stage the same retained route schema", async () => {
  const [cold, successor] = await Promise.all(["browser-cold-route.patch", "browser-successor-route.patch"]
    .map(name => Bun.file(new URL(name, import.meta.url)).text()));
  const schemaSection = (patch: string) => patch.split("\n--- a/")[0];
  expect(schemaSection(cold)).toBe(schemaSection(successor));
  expect(schemaSection(cold)).toContain('"required": ["sourceCutDigest"]');
  expect(cold).toContain("return runRetainedBrowserColdV1(");
  expect(successor).toContain("return runRetainedBrowserSuccessorV1(");
});
