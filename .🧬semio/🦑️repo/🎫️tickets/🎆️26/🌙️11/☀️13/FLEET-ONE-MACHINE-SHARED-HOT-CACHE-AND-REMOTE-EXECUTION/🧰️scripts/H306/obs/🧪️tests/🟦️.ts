/** 👁️ Laws of the observed-something preload: a real `bun test` process with the preload fails every test that made no assertion, counts `expect` and every form of `node:assert`, honours the off switch (the exempt list is proved on the hook), and answers the same rows an independent Python reading of the runner output gives. */
import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import corpus from "./🧫️fixtures/🔣️.json";
import {installTestObservedLawV1, testObservedExemptV1, testObservedLawV1, testObservedModeV1} from "../🟦️.ts";

const here = (file: string) => fileURLToPath(new URL(file, import.meta.url));
const run = (row: (typeof corpus.files)[number]) => {
  const directory = mkdtempSync(join(tmpdir(), "observed-"));
  try {
    for (const [name, text] of Object.entries(row.files)) writeFileSync(join(directory, name), text);
    const answer = spawnSync(process.execPath, ["test", "--preload", here("../📜️script.ts"), "./a.test.ts"], {cwd: directory, encoding: "utf8", env: {...process.env, ...row.environment}});
    return {output: answer.stdout + answer.stderr, status: answer.status};
  } finally { rmSync(directory, {recursive: true, force: true}); }
};
const outcomes = (output: string, tests: readonly string[]) => {
  const failed = [...output.matchAll(/^\(fail\) (.*?)(?: \[[\d.]+m?s\])?$/gmu)].map((match) => match[1]!);
  const count = (word: string) => Number(new RegExp(`^\\s*(\\d+) ${word}$`, "mu").exec(output)?.[1] ?? 0);
  return {failed, passCount: count("pass"), failCount: count("fail"), passed: tests.filter((name) => !failed.includes(name))};
};

test("the fixture is closed under its schema", () => {
  const ajv = new Ajv({strict: false});
  const rows = corpus.files.map((row) => ({name: row.name, environment: row.environment, exempt: row.exempt, tests: row.tests, passed: row.passed, failed: row.failed}));
  expect(ajv.validate({definitions: schema.definitions, $ref: "#/definitions/Corpus"}, {version: 1, files: rows}), JSON.stringify(ajv.errors)).toBe(true);
  expect(corpus.files.length).toBeGreaterThan(0);
});

test("the authored law is closed: known modes, enforce by default, no exemption without a reason", () => {
  const ajv = new Ajv({strict: false});
  expect(testObservedLawV1.modes).toEqual(["enforce", "off"]);
  expect(testObservedLawV1.defaultMode).toBe("enforce");
  for (const row of testObservedLawV1.exempt) expect(ajv.validate({definitions: schema.definitions, $ref: "#/definitions/Exemption"}, row), JSON.stringify(ajv.errors)).toBe(true);
  expect(testObservedModeV1({})).toBe("enforce");
  expect(testObservedModeV1({[testObservedLawV1.modeVariable]: "off"})).toBe("off");
  expect(testObservedModeV1({[testObservedLawV1.modeVariable]: "OFF"})).toBe("enforce");
});

test("an exempt file matches by repository-relative path at a directory boundary only", () => {
  const exempt = [{path: "a/b.ts", reason: "x"}];
  expect(testObservedExemptV1("/repo/a/b.ts", exempt)).toBe(true);
  expect(testObservedExemptV1("C:\\repo\\a\\b.ts", exempt)).toBe(true);
  expect(testObservedExemptV1("/repo/xa/b.ts", exempt)).toBe(false);
  expect(testObservedExemptV1("/repo/a/b.tsx", exempt)).toBe(false);
});

test("installing the law registers one hook before every test and answers whether it is armed", () => {
  const hooks: (() => void)[] = [], calls: string[] = [];
  const host = {beforeEach: (hook: () => void) => void hooks.push(hook), expect: {hasAssertions: () => void calls.push("has")}, file: () => "/repo/x.test.ts"};
  expect(installTestObservedLawV1(host, {SEMIO_TEST_OBSERVED: "off"})).toBe(false);
  expect(hooks.length).toBe(0);
  expect(installTestObservedLawV1(host, {}, [])).toBe(true);
  hooks[0]!();
  expect(calls).toEqual(["has"]);
  const exempt = {...host, file: () => "/repo/legacy.test.ts"};
  hooks.length = 0;
  installTestObservedLawV1(exempt, {}, [{path: "legacy.test.ts", reason: "x"}]);
  hooks[0]!();
  expect(calls).toEqual(["has"]);
});

for (const row of corpus.files) {
  test("a real bun test process: " + row.name, () => {
    const answer = run(row);
    const {passed, failed, passCount, failCount} = outcomes(answer.output, row.tests);
    expect(passed).toEqual(row.passed);
    expect(failed.filter((name) => row.tests.includes(name))).toEqual(row.failed);
    expect([passCount, failCount]).toEqual([row.passed.length, row.failed.length]);
    expect(answer.status === 0).toBe(row.failed.length === 0);
  }, 60000);
}
