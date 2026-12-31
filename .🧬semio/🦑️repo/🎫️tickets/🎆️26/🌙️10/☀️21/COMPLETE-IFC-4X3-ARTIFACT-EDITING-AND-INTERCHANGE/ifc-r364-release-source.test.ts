/** 🔑 Checks that successor releases can consume the complete installed R364 source. */
import { expect, test } from "bun:test";
import { readR364ReleaseSource } from "./ifc-r364-release-source.ts";
import { updates } from "./ifc-standalone-r364-portable.ts";

const testFiles = new Map(updates);
const read = (file: string): string => {
  const text = testFiles.get(file);
  if (text === undefined) throw Error("missing installer postimage " + file);
  return text;
};

test("the complete installed postimages produce the exact R364 overlay", async () => {
  expect(await readR364ReleaseSource(read)).toEqual(updates);
});

test("R364 app with an incomplete or changed companion file is refused", async () => {
  const file = [...testFiles.keys()].find(path => path.endsWith("/owned-bucket.ts"))!;
  const changed = (path: string) => path === file ? read(path) + "\n" : read(path);
  const missing = (path: string) => path === file ? (() => { throw Error("missing postimage"); })() : read(path);
  await expect(readR364ReleaseSource(changed)).rejects.toThrow("R364 installed source postimage");
  await expect(readR364ReleaseSource(missing)).rejects.toThrow("missing postimage");
});
