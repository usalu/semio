/** 🧪️ Shared forms against the fixtures Rust reads too, with Ajv and the shell's own link codec. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readLaunchLink, writeLaunchLink } from "../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔗️launch-link/🟦️.ts";
import { mergeAnswers, openSharedForm, readAnswerFile, sharedFormEnvelope } from "../🟦️.ts";
import answers from "../🧫️fixtures/🔣️answers.json";
import answerSchema from "../🧬️schema/🔣️answers.json";
import cases from "../🧫️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.json";

const valid = new Ajv().compile(schema);

for (const entry of cases) {
  test(entry.name, () => {
    const opened = openSharedForm(entry.payload, entry.parameters as Record<string, string>);
    if (entry.refused) return void expect(opened).toBeNull();
    expect(valid(JSON.parse(entry.payload))).toBe(true);
    expect(opened).toEqual({ title: entry.title!, definition: entry.definition as never });
  });
}

test("a shared form survives the link it travels in", async () => {
  const form = openSharedForm(cases[0]!.payload, {})!;
  const written = await writeLaunchLink({ origin: "https://example.test", pathname: "/", hash: "" }, sharedFormEnvelope(form));
  if (written.kind !== "link") throw new Error("refused");
  const read = await readLaunchLink(new URL(written.url).hash);
  if (read.kind !== "launch") throw new Error("unread");
  expect(read.envelope.mode).toBe("fill");
  expect(openSharedForm(read.envelope.payload, {})).toEqual(form);
});

const validAnswers = new Ajv().compile(answerSchema);
const held = (rows: typeof answers[number]["held"]) => readAnswerFile(JSON.stringify({ schema: "forms.answers", responses: rows }))!;

for (const entry of answers) {
  test(`answer file: ${entry.name}`, () => {
    const incoming = readAnswerFile(entry.file);
    if (entry.refused) return void expect(incoming).toBeNull();
    expect(validAnswers(JSON.parse(entry.file))).toBe(true);
    const merged = mergeAnswers(held(entry.held), incoming!);
    expect({ added: merged.added.map((response) => response.id), present: merged.present, conflicting: merged.conflicting }).toEqual({ added: entry.added!, present: entry.present!, conflicting: entry.conflicting! });
  });
}
