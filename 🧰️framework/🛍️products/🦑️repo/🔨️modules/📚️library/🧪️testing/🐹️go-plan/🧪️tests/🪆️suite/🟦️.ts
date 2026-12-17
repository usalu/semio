import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, sep } from "node:path";
import Ajv from "ajv";
import { canonicalGoPlan, writeCanonicalGoWorkspaceOverlay } from "../../🟦️.ts";
import schema from "../../🧬️schema/suite.json";
import fixture from "./🔣️.json";

test("the canonical Go runner projects the neutral suite in either file order", () => {
  const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!artifacts) throw Error("Issued test artifacts required");
  const ajv = new Ajv({ strict: true });
  const validateFixture = ajv.compile({ ...schema, $ref: "#/definitions/Fixture" });
  expect(validateFixture(fixture), JSON.stringify(validateFixture.errors)).toBe(true);
  const validateSuite = new Ajv({ strict: true }).compile(schema);
  const files = Object.keys(fixture.files).sort() as (keyof typeof fixture.files)[];
  for (const order of fixture.checks.fileOrders) {
    const entries = order === "forward" ? files : [...files].reverse();
    const root = mkdtempSync(join(realpathSync(artifacts), "go-suite-"));
    try {
      for (const path of entries) {
        const input = join(root, path);
        mkdirSync(dirname(input), { recursive: true });
        writeFileSync(input, fixture.files[path]);
      }
      const observed = canonicalGoPlan(join(root, fixture.module), fixture.layout);
      const path = (value: string) => relative(root, value).split(sep).join("/");
      const rows = (items: Readonly<Record<string, string>>) => Object.keys(items).sort().map((key) => [path(key), path(items[key]!)]);
      const suite = {
        packages: observed.packages,
        sourceReplacements: rows(observed.sourceReplacements),
        testReplacements: rows(observed.testReplacements),
      };
      expect(validateSuite(suite), JSON.stringify(validateSuite.errors)).toBe(true);
      expect(suite).toEqual(fixture.expected);
      expect(rows(observed.replacements)).toEqual([...fixture.expected.sourceReplacements, ...fixture.expected.testReplacements]
        .sort(([left], [right]) => left! < right! ? -1 : Number(left !== right)));
      const dependency = fixture.checks.discardedDependencyTest;
      expect(() => canonicalGoPlan(join(root, dependency.module), fixture.layout)).toThrow(join(root, dependency.target));

      const adopted = fixture.expected.testReplacements.find(([, input]) => input === "suite/tests/black/file.go");
      if (!adopted) throw Error("Missing language-neutral owner case");
      const collision = join(root, adopted[0]!);
      writeFileSync(collision, "package suite_test\n");
      expect(() => canonicalGoPlan(join(root, fixture.module), fixture.layout)).toThrow(collision);
      const output = join(root, "workspace-overlay.json");
      writeCanonicalGoWorkspaceOverlay(output, [join(root, fixture.module), join(root, dependency.module)], fixture.layout);
      expect(rows(JSON.parse(readFileSync(output, "utf8")).Replace)).toEqual(fixture.expected.sourceReplacements);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  }
});
