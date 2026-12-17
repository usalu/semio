import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { sha256 } from "@noble/hashes/sha2.js";
import { canonicalGoPlan } from "../../🟦️.ts";
import fixture from "./🔣️.json";

const layout = {
  testsDirectory: "tests", implementationFilename: "file.go", packagesDirectory: "packages", languageDirectory: "go",
  opaqueDirectoryNames: ["fixtures", "oracles", "packages"], sourceDirectoryNames: ["member"],
};

for (const row of fixture.cases) {
  test(`canonical Go plans account for ${row.name}`, () => {
    const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
    if (!artifacts) throw Error("Issued test artifacts required");
    const work = mkdtempSync(join(realpathSync(artifacts), "go-replace-"));
    try {
      const root = join(work, "subject");
      mkdirSync(root);
      writeFileSync(join(root, "go.mod"), `module example.test/subject\n\n${row.declaration}\n`);
      writeFileSync(join(root, "root.go"), "package subject\n");
      const expected: Record<string, string> = {};
      if (row.directory) {
        const dependency = join(work, row.directory);
        mkdirSync(join(dependency, "member"), { recursive: true });
        writeFileSync(join(dependency, "go.mod"), "module example.test/dependency\n");
        const source = join(dependency, "member", "file.go");
        writeFileSync(source, "package dependency\n");
        const digest = Buffer.from(sha256(new TextEncoder().encode("member/file.go"))).toString("hex").slice(0, 16);
        expect(fixture.memberVirtual).toBe(`zz_semio_${digest}.go`);
        expected[join(dependency, fixture.memberVirtual)] = source;
      }
      const plan = canonicalGoPlan(root, layout);
      expect(plan.packages, row.name).toEqual(["."]);
      expect(plan.sourceReplacements, row.name).toEqual(expected);
      expect(plan.testReplacements, row.name).toEqual({});
    } finally {
      rmSync(work, { recursive: true, force: true });
    }
  });
}
