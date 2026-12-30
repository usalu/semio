import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./pages-payload.json";
import {pagesPayloadFiles, pagesPayloadSize} from "./pages-payload.ts";

test.each(fixture.cases)("the projected Pages budget matches independent accounting for $name", row => {
  using database = new Database(":memory:");
  const expected = database.query("select total(value) as bytes, total(value) < 1000000000 as withinLimit from json_each(?1)")
    .get(JSON.stringify(row.files)) as {bytes: number; withinLimit: number};
  const result = pagesPayloadSize(row.files);
  expect(result.bytes).toBe(expected.bytes);
  expect(result.withinLimit).toBe(row.withinLimit);
  expect(Boolean(expected.withinLimit)).toBe(row.withinLimit);
});

test("the projection counts the retained site and newly installed files together", () => {
  const generated = join(import.meta.dirname, "..", "🗑️generated");
  mkdirSync(generated, {recursive: true});
  const root = mkdtempSync(join(generated, "payload-"));
  try {
    const previous = join(root, "previous"), next = join(root, "next");
    mkdirSync(join(previous, ".git"), {recursive: true});
    mkdirSync(join(previous, "retained"));
    mkdirSync(next);
    writeFileSync(join(previous, ".git", "object"), "Git state");
    writeFileSync(join(previous, "index.html"), "old index");
    writeFileSync(join(previous, "retained", "bundle"), "abc");
    writeFileSync(join(next, "index.html"), "new index file");
    writeFileSync(join(next, "bundle"), "xy");
    const payload = [...pagesPayloadFiles(previous, new Set(["index.html"])), ...pagesPayloadFiles(next)];
    expect(payload.sort((a, b) => a - b)).toEqual([2, 3, 14]);
    expect(pagesPayloadSize(payload)).toEqual({bytes: 19, limit: 1000000000, withinLimit: true});
  } finally { rmSync(root, {recursive: true, force: true}); }
});

test("an indirect entry cannot supply a Pages payload", () => {
  const generated = join(import.meta.dirname, "..", "🗑️generated");
  mkdirSync(generated, {recursive: true});
  const root = mkdtempSync(join(generated, "payload-"));
  try {
    const candidate = join(root, "candidate"), outside = join(root, "outside");
    mkdirSync(candidate);
    mkdirSync(outside);
    writeFileSync(join(outside, "asset"), "bytes from outside the payload");
    symlinkSync(outside, join(candidate, fixture.indirect.entry), "junction");
    expect(() => [...pagesPayloadFiles(candidate)]).toThrow(fixture.indirect.refusal);
  } finally { rmSync(root, {recursive: true, force: true}); }
});
