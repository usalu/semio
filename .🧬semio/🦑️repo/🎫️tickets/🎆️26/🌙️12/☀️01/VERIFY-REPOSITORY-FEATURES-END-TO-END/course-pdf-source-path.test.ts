import { test, expect } from "bun:test";
import { resolve } from "node:path";
import { readFileSync } from "node:fs";
const { printSourceReferenceMapV1, printSourceReferenceTextV1, printCompilerName } = await import(resolve(process.cwd(), "🧰️framework/🛍️products/📓️print/🔨️modules/📥️source-staging/🟦️.ts"));

test("course source staging does not map a logo owned only by the shared library roster", () => {
  const logo = "🖼️assets/🪧️logo/🎓️luh/☀️logo.png";
  const map = printSourceReferenceMapV1(["en.tex", "en.content.tex", "geometry.tex", "icons.json"]);
  expect(printSourceReferenceTextV1(logo, map)).toBe(logo);
  expect(logo.split("/").map(printCompilerName).join("/")).toBe("assets/logo/luh/logo.png");
});

for (const language of ["en", "de"]) test(language + " course source points at the staged shared logo", () => {
  const root = resolve(process.cwd(), "🎓️teaching/🏛️architecture/📐️parametric/📝️assignment");
  const source = readFileSync(resolve(root, language + ".content.tex"), "utf8");
  const names = printSourceReferenceMapV1([language + ".tex", language + ".content.tex", "geometry.tex", "icons.json"]);
  expect(printSourceReferenceTextV1(source, names)).toContain("\\footerlogos{assets/logo/luh/logo.png}");
});
