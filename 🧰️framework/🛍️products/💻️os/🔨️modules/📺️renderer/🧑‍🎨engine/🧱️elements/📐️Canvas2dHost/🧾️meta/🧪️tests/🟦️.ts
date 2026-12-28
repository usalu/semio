/** 🧾️ Law: a canvas picture is read through its records; its name is never searched or parsed as its text. */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { canvas2dManifestPicture } from "@semio-tech/framework";
import { canvasMetaValueV1, canvasMetaV1 } from "../🟦️.ts";

const renderer = join(import.meta.dirname, "../../..");

const sources = (folder: string): string[] => readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
  const path = join(folder, entry.name);
  if (entry.isDirectory()) return entry.name === "🧪️tests" || entry.name === "📖️stories" || entry.name === "node_modules" ? [] : sources(path);
  return /(?<!\.test)\.tsx?$/.test(entry.name) ? [path] : [];
});

test("no reader takes the name of a picture for its text", () => {
  const offending = sources(renderer).filter((file) => /layersJson\??\.(includes|indexOf|match|search|startsWith)\(|JSON\.parse\(\s*(scene\??\.)?layersJson\b/.test(readFileSync(file, "utf8")));
  expect(offending.map((file) => relative(renderer, file))).toEqual([]);
});

test("what a picture says is read the same from its name and from its text", () => {
  const records = [{ id: "a" }, { id: "meta:utility", role: "meta", textAhead: true }, { id: "meta:more", role: "meta", colourVision: { mode: "protan" } }];
  const named = canvas2dManifestPicture([{ id: "chunk", content: "1", records: records.length }], new Map([["1", records]]), new Map()).layersJson;
  for (const picture of [named, JSON.stringify(records)]) {
    expect([canvasMetaV1(picture).length, canvasMetaValueV1(picture, "textAhead"), canvasMetaValueV1(picture, "colourVision"), canvasMetaValueV1(picture, "cursors")]).toEqual([2, true, { mode: "protan" }, undefined]);
  }
  expect(canvasMetaV1(undefined)).toEqual([]);
});
