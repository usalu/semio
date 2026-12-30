/** 🧪️ The sealer writes exactly the answer of the cases it shares with the reader, and renews only what moved. */
import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import Ajv from "ajv/dist/2020";
import { answerPath, sealDirectAnswersV1 } from "../../../../🕸️graph/🎲️computed-imports/🔏️answers/🟦️";
import schema from "../../../../🕸️graph/🎲️computed-imports/🧬️schema/🔣️.json";
import cases from "../../../../🗂️queries/🧪️tests/direct-answer.json";

test("a sealed answer is the one the reader expects", async () => {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "direct-answer-")));
  const write = (path: string, text: string) => { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); };
  try {
    for (const [path, text] of Object.entries(cases.files)) write(path, text);
    const [project, key] = cases.script.task.split(":") as [string, string];
    write("app/📋️project.json", JSON.stringify({ name: project, targets: { [key]: { executor: "repo:script", options: { cwd: "app", command: `repo ${cases.script.argv.join(" ")}` } } } }));
    write("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json", "{}");
    Bun.spawnSync(["git", "init", "-q", root]);
    expect(await sealDirectAnswersV1(root)).toEqual({ written: 1, kept: 0, removed: 0 });
    const answer = JSON.parse(readFileSync(answerPath(root, cases.script.task), "utf8"));
    expect(new Ajv({ strict: false }).compile({ $defs: schema.$defs, $ref: "#/$defs/Answer" })(answer)).toBe(true);
    expect({ free: answer.free, files: answer.files.map((row: string[]) => row[0]).filter((path: string) => !path.endsWith("taxonomy.json")), absent: answer.absent.filter((path: string) => cases.answer.absent.includes(path)), argv: answer.argv, cwd: answer.cwd })
      .toEqual({ ...cases.answer, argv: cases.script.argv, cwd: cases.script.cwd });
    expect(await sealDirectAnswersV1(root)).toEqual({ written: 0, kept: 1, removed: 0 });
    write("app/part.ts", "export const part = 22;\n");
    expect(await sealDirectAnswersV1(root)).toEqual({ written: 1, kept: 0, removed: 0 });
    write("app/📋️project.json", JSON.stringify({ name: project, targets: {} }));
    expect(await sealDirectAnswersV1(root)).toEqual({ written: 0, kept: 0, removed: 1 });
  } finally { rmSync(root, { recursive: true }); }
});
