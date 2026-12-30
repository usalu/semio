import { expect, test } from "bun:test";
import Ajv from "ajv";
import { resolve } from "node:path";
import { normsNpmNotices, requireNormsNpmNoticesV1 } from "../🔨️modules/⚖️licences/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/npm-notices.json" with { type: "json" };

test("validates the captured npm notices and requires the copied runtime packages", () => {
  const validate = new Ajv().compile(schema.definitions.NpmNotices);
  expect(validate(fixture.manifest)).toBe(true);
  expect(requireNormsNpmNoticesV1(fixture.manifest)).toEqual(fixture.manifest.notices);
  const incomplete = { ...fixture.manifest, notices: fixture.manifest.notices.filter(notice => notice.name !== fixture.missingPackage) };
  expect(() => requireNormsNpmNoticesV1(incomplete)).toThrow(fixture.missingPackage);
  const invalid = { ...fixture.manifest, notices: [{ ...fixture.manifest.notices[0], group: "Rust" }] };
  expect(validate(invalid)).toBe(false);
  expect(() => requireNormsNpmNoticesV1(invalid)).toThrow("Invalid Norms npm notices");
});

test("strict capture refuses a missing filesystem package but ignores virtual modules", () => {
  const path = resolve(import.meta.dirname, "🧫️fixtures/node_modules/semio-missing-npm-package/index.js");
  expect(() => normsNpmNotices([`\0${path}?commonjs-proxy`], [], "@semio-tech/", { strict: true })).toThrow("semio-missing-npm-package");
  expect(normsNpmNotices([`\0virtual:${path}`], [], "@semio-tech/", { strict: true })).toEqual([]);
});
