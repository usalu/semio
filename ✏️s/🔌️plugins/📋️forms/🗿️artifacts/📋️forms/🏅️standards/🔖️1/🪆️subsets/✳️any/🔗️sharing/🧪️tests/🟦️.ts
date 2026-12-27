/** 🧪️ Shared forms against the fixtures Rust reads too, with Ajv and the shell's own link codec. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { binary64 } from "@semio-tech/framework/value/ieee754";
import { readLaunchLink, writeLaunchLink } from "../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔗️launch-link/🟦️.ts";
import { parseFormsJsonDefinition } from "../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
import { mergeAnswers, openSharedForm, readAnswerFile, sharedFormEnvelope } from "../🟦️.ts";
import { applyResponseEvent } from "../../🧬️schema/📨️response/🟦️.ts";
import equivalence from "../🧫️fixtures/🔣️merge-equivalence.json";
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

test("answer merge identity fixture agrees with a Lodash first-match oracle", async () => {
  const lodash = (await import("lodash")).default;
  for (const row of answers.filter((entry) => !entry.refused)) {
    const file = JSON.parse(row.file), known = lodash.uniqBy(row.held, "id"), added: string[] = [], present: string[] = [], conflicting: string[] = [];
    for (const response of file.responses) {
      const existing = lodash.find(known, { id: response.id });
      if (!existing) { known.push(response); added.push(response.id); }
      else (lodash.isEqual(existing, response) ? present : conflicting).push(response.id);
    }
    expect({ added, present, conflicting }, row.name).toEqual({ added: row.added!, present: row.present!, conflicting: row.conflicting! });
  }
});

test("answer merge uses a linear number of identity reads", () => {
  let reads = 0;
  const response = (id: string): import("../../🧬️schema/📨️response/🟦️.ts").FormsResponse => ({
    get id() { reads++; return id; },
    submittedAt: 1,
    definitionVersion: "1",
    answers: [],
  });
  const count = 5000, held = Array.from({ length: count }, (_, i) => response("held-" + i)), incoming = Array.from({ length: count }, (_, i) => response("new-" + i));
  const result = mergeAnswers(held, incoming);
  expect(result.added.length).toBe(count);
  expect(reads).toBeLessThanOrEqual(4 * (held.length + incoming.length));
});

test("answer merging shares event retry equivalence and keeps metadata conflicts", async () => {
  const incoming = (await readAnswerFile(equivalence.file))!;
  expect(validAnswers(JSON.parse(equivalence.file))).toBe(true);
  const response = incoming[0]!;
  const held = { ...response, answers: response.answers.map(answer => ({ ...answer, value: {kind:"signed" as const, value:BigInt(equivalence.signed)} })) };
  expect(applyResponseEvent([held], {mutation:"commitResponse",response})).toEqual([held]);
  expect(mergeAnswers([held], incoming)).toEqual({added:[],present:[equivalence.expectedId],conflicting:[]});
  for (const changed of [
    {...response,submittedAt:equivalence.changedTime},
    {...response,definitionVersion:equivalence.changedVersion},
    {...response,answers:[{...response.answers[0]!,label:equivalence.changedLabel}]},
    {...response,answers:[{...response.answers[0]!,value:{kind:"unsigned" as const,value:BigInt(equivalence.changedValue)}}]},
  ]) {
    expect(mergeAnswers([held],[changed])).toEqual({added:[],present:[],conflicting:[equivalence.expectedId]});
    expect(()=>applyResponseEvent([held],{mutation:"commitResponse",response:changed})).toThrow("mutation.duplicate-id");
  }
});

test("positive and negative floating zero remain distinct response identities", async () => {
  const incoming = (await readAnswerFile(equivalence.negativeZeroFile))!;
  const response = incoming[0]!;
  const parsed = response.answers[0]!.value;
  expect(parsed.kind).toBe("float");
  if (parsed.kind !== "float") throw Error("float expected");
  const oracle = new DataView(new ArrayBuffer(8));
  oracle.setFloat64(0,-0);
  expect(parsed.value.bits).toBe(oracle.getBigUint64(0));
  const held = {...response, answers:response.answers.map(answer=>({...answer,value:{kind:"float" as const,value:binary64(0)}}))};
  oracle.setFloat64(0,0);
  expect(held.answers[0]!.value.value.bits).toBe(oracle.getBigUint64(0));
  expect(mergeAnswers([held],incoming)).toEqual({added:[],present:[],conflicting:[equivalence.expectedId]});
  expect(()=>applyResponseEvent([held],{mutation:"commitResponse",response})).toThrow("mutation.duplicate-id");
});
