/** 🧪️ Shared forms against the fixtures Rust reads too, with Ajv and the shell's own link codec. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readLaunchLink, writeLaunchLink } from "../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔗️launch-link/🟦️.ts";
import { parseFormsJsonDefinition } from "../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
import { mergeAnswers, openSharedForm, readAnswerFile, sharedFormEnvelope } from "../🟦️.ts";
import answers from "../🧫️fixtures/🔣️answers.json";
import answerSchema from "../🧬️schema/🔣️answers.json";
import cases from "../🧫️fixtures/🔣️.json";
import precision from "../🧫️fixtures/🔣️precision.json";
import schema from "../🧬️schema/🔣️.json";

const valid = new Ajv().compile(schema);

for (const entry of cases) {
  test(entry.name, async () => {
    const opened = await openSharedForm(entry.payload, entry.parameters as Record<string, string>);
    if (entry.refused) return void expect(opened).toBeNull();
    expect(valid(JSON.parse(entry.payload))).toBe(true);
    expect(opened).toEqual({ title: entry.title!, definition: parseFormsJsonDefinition(entry.definition) });
  });
}

test("a shared form survives the link it travels in", async () => {
  const form = (await openSharedForm(cases[0]!.payload, {}))!;
  const written = await writeLaunchLink({ origin: "https://example.test", pathname: "/", hash: "" }, sharedFormEnvelope(form));
  if (written.kind !== "link") throw new Error("refused");
  const read = await readLaunchLink(new URL(written.url).hash);
  if (read.kind !== "launch") throw new Error("unread");
  expect(read.envelope.mode).toBe("fill");
  expect(await openSharedForm(read.envelope.payload, {})).toEqual(form);
});

const validAnswers = new Ajv().compile(answerSchema);
const held = async (rows: typeof answers[number]["held"]) => (await readAnswerFile(JSON.stringify({ schema: "forms.answers", responses: rows })))!;

for (const entry of answers) {
  test(`answer file: ${entry.name}`, async () => {
    const incoming = await readAnswerFile(entry.file);
    if (entry.refused) return void expect(incoming).toBeNull();
    expect(validAnswers(JSON.parse(entry.file))).toBe(true);
    const merged = mergeAnswers(await held(entry.held), incoming!);
    expect({ added: merged.added.map((response) => response.id), present: merged.present, conflicting: merged.conflicting }).toEqual({ added: entry.added!, present: entry.present!, conflicting: entry.conflicting! });
  });
}

test("literal defaults and prefills survive a share envelope", async () => {
  const form = (await openSharedForm(cases[1]!.payload, { n: "42" }))!;
  expect(form.definition.steps[0]!.blocks[0]!.default).toEqual({ kind: "unsigned", value: 42n });
  const envelope = sharedFormEnvelope(form);
  expect(valid(JSON.parse(envelope.payload))).toBe(true);
  expect(JSON.parse(envelope.payload).definition.steps[0].blocks[0].default).toBe(42);
  expect(await openSharedForm(envelope.payload, {})).toEqual(form);
});

test("large integers survive links and answer files", async () => {
  const form = (await openSharedForm(precision.payload, {}))!;
  const block = form.definition.steps[0]!.blocks[0]!;
  expect(block.default).toEqual({ kind: "unsigned", value: 9007199254740993n });
  const envelope = sharedFormEnvelope(form);
  expect(envelope.payload).toBe(precision.payload);
  expect(await openSharedForm(envelope.payload, {})).toEqual(form);
  const prefilled = (await openSharedForm(precision.payload, precision.parameters))!;
  expect(prefilled.definition.steps[0]!.blocks[0]!.default).toEqual({ kind: "unsigned", value: 9007199254740993n });
  const answers = (await readAnswerFile(precision.answer))!;
  expect(answers[0]!.answers[0]!.value).toEqual({ kind: "unsigned", value: 9007199254740993n });
});

test("sharing reads honor progress and cancellation", async () => {
  const progress: number[] = []; let yields = 0;
  const control = { maximumBytes: 10000, maximumNodes: 1000, maximumDepth: 64, chunk: 16, cancelled: () => false, progress: (value: { bytes: number }) => progress.push(value.bytes), yield: async () => { yields++; } };
  expect(await openSharedForm(precision.payload, {}, control)).not.toBeNull();
  expect(progress.at(-1)).toBeGreaterThan(0);
  expect(yields).toBeGreaterThan(0);
  expect(await readAnswerFile(precision.answer, { ...control, cancelled: () => true })).toBeNull();
  expect(await openSharedForm(precision.payload, {}, { ...control, maximumBytes: 8 })).toBeNull();
});
