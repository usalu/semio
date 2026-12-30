import base from "./draw-unstored-missing-vitest-dec30.mjs";

const diagnostic = "\0draw-recovery-unavailable-section";
export default {
  ...base, plugins: [{
    name: "unavailable-shared-analytic-section-for-recovery-test",
    enforce: "pre",
    resolveId(source, importer) {
      if (source === "./✂️section/📐️analytic/🟦️.ts" && importer?.endsWith("/🖋️drawing/🟦️.ts")) return diagnostic;
    },
    load(id) {
      if (id === diagnostic) return 'export function analyticSectionBodies() { throw Error("Shared section outside Draw recovery test"); }';
    },
  }],
};
