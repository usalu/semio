/** 🧪️ The quiz material in pieces: the index of the course weighs next to nothing against the documents, a body holds one language only (checked through the draft-07 contract with the third-party validator ajv, with every text of the document reduced alike), the languages merge back into the whole document, and the revision names the whole document whatever pieces arrived.
 * @see ../../🏗️builder/🌐️vite/🗜️quiz-material/🟦️.ts — the build step under test
 * @see ../../📚️course/🧩️pieces/🟦️.ts — the material it feeds */
import { localesHeld, materialRevision, mergeLocales, monolingual, quizIndexEntry, courseViewOf, courseView, type Course, type Quiz } from "@semio-tech/course";
import { wholeMaterial } from "../../../../../🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";
import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import * as material from "../../📚️course/🟦️.ts";
import * as pieces from "../../📚️course/🧩️pieces/🟦️.ts";

const siteRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path: string): unknown => JSON.parse(readFileSync(path, "utf8"));
const course = read(resolve(siteRoot, "🔣️.json")) as Course;
const quizzes = course.quizzes.map((path) => read(resolve(siteRoot, path)) as Quiz);
const locales = Object.keys(course.title);
const schema = read(resolve(siteRoot, "../../../🧰️framework/🛍️products/📚️course/🧬️schema/🔣️.json")) as { readonly $id: string };
const ajv = new Ajv({ strict: false, allErrors: true });
ajv.addSchema(schema);
const validView = ajv.compile({ $ref: `${schema.$id}#/$defs/CourseView` });

describe("quiz material in pieces", () => {
  it("keeps the languages of the material the languages of the course's title", () => {
    expect(pieces.ARCHITECTURE_COURSE_LOCALES).toEqual(locales);
  });

  it("makes the course view from index entries the same view as from the whole documents, valid against the contract", async () => {
    const shipped = await material.loadArchitectureCourseMaterial();
    const viewed = courseViewOf(course, shipped.quizzes.map(({ revision: _revision, ...listed }) => listed));
    expect(viewed).toEqual(courseView(course, quizzes));
    expect(validView(viewed) ? [] : validView.errors).toEqual([]);
  });

  it("names the revision of the whole document", async () => {
    const shipped = await material.loadArchitectureCourseMaterial();
    expect(shipped.quizzes.map(({ revision }) => revision)).toEqual(quizzes.map(materialRevision));
    expect(new Set(shipped.quizzes.map(({ revision }) => revision)).size).toBe(quizzes.length);
  });

  it("weighs the index at a fraction of the documents", async () => {
    const shipped = await material.loadArchitectureCourseMaterial();
    const packed = (value: unknown): number => gzipSync(JSON.stringify(value)).length;
    expect(packed(shipped.quizzes)).toBeLessThan(packed(quizzes) / 8);
  });

  for (const locale of locales) {
    it(`serves a body of every quiz in ${locale} alone, every text of it reduced alike`, async () => {
      const shipped = await material.loadArchitectureCourseMaterial();
      for (const quiz of quizzes) {
        const body = await shipped.body(quiz.id, [locale], new AbortController().signal);
        expect(localesHeld(body, locales)).toEqual([locale]);
        expect(JSON.stringify(body)).not.toContain(`"${locales.find((other) => other !== locale)}":`);
        expect(body).toEqual(monolingual(quiz, [locale], locales));
      }
    });
  }

  it("merges the bodies of two languages back into the whole document", () => {
    for (const quiz of quizzes) {
      const [first, second] = locales;
      expect(mergeLocales(monolingual(quiz, [first!], locales), monolingual(quiz, [second!], locales), locales)).toEqual(quiz);
    }
  });

  it("reduces and merges a text like any plain object walk would", () => {
    const text = { title: { en: "Heat", de: "Wärme" }, list: [{ en: "a", de: "b" }, 3], other: { kind: "x", en: "kept" } };
    expect(monolingual(text, ["de"], locales)).toEqual({ title: { de: "Wärme" }, list: [{ de: "b" }, 3], other: { kind: "x", en: "kept" } });
    expect(mergeLocales(monolingual(text, ["de"], locales), monolingual(text, ["en"], locales), locales)).toEqual(text);
  });

  it("derives the index of a test's whole quizzes exactly as the build does", async () => {
    const shipped = await material.loadArchitectureCourseMaterial();
    expect(wholeMaterial(course, quizzes).quizzes).toEqual(shipped.quizzes);
    expect(quizzes.map(quizIndexEntry)).toEqual(shipped.quizzes);
  });

  it("refuses a body in a language the course does not speak, and a cancelled fetch", async () => {
    const shipped = await material.loadArchitectureCourseMaterial();
    await expect(shipped.body(quizzes[0]!.id, ["xx"], new AbortController().signal)).rejects.toThrow();
    const aborted = new AbortController();
    aborted.abort();
    await expect(shipped.body(quizzes[0]!.id, locales, aborted.signal)).rejects.toThrow();
  });
});
