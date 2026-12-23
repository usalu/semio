import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

type TypedFault = Readonly<{ origin: string; code: string; severity: string; message: string; scope: Readonly<Record<string, string>>; span?: Readonly<{ line: number; column: number; length: number }>; params?: Readonly<Record<string, string>>; retryable: boolean }>;
type Entry = "progress" | "checkpoint" | "yield" | "complete" | "cancelled" | Readonly<{ fault: string | TypedFault }> | Readonly<{ refusal: Readonly<{ code: string; message: string }> }>;
type Refusal = Readonly<{ code: string; message?: string }>;
type Verdict = Readonly<{ steps: number } | { fault: Refusal }>;
type Fixture = Readonly<{ why: string; budget: Readonly<{ wallMicros: number; turns: number }>; cases: Readonly<{ name: string; clockMicrosPerRead: number; cancelled?: boolean; cancelAfterTurns?: number; script: Entry[]; verdict: Verdict }>[] }>;

const ajv = new Ajv({ strict: true, allErrors: true });

const resumeRows = JSON.parse(readFileSync(new URL("../🧫️fixtures/preview-ack-resume.json", import.meta.url), "utf8")) as ReadonlyArray<Readonly<{ acknowledged: boolean; funded: boolean; yielding: boolean; cancelled: boolean; resume: boolean }>>;
const resumeSchema = ajv.compile({ type: "object", required: ["acknowledged", "funded", "yielding", "cancelled"], properties: { acknowledged: { const: true }, funded: { const: true }, yielding: { const: false }, cancelled: { const: false } } });
for (const row of resumeRows) assert.equal(resumeSchema(row), row.resume);


/** 🧪️ One JSON Schema compiled by AJV as a plain predicate — a match decides a branch, it never narrows the value's static type. */
function schemaKind(schema: Readonly<Record<string, unknown>>): (value: unknown) => boolean {
  const validate = ajv.compile(schema);
  return (value) => validate(value);
}

/** 📜️ Every outcome kind of the verdict as one JSON Schema over a script entry or a fault detail, evaluated by AJV — the third-party engine. */
const kinds = {
  complete: schemaKind({ const: "complete" }),
  cancelled: schemaKind({ const: "cancelled" }),
  fault: schemaKind({ type: "object", required: ["fault"], properties: { fault: { anyOf: [{ type: "string" }, { type: "object" }] } } }),
  refusal: schemaKind({ type: "object", additionalProperties: false, required: ["refusal"], properties: { refusal: { type: "object", additionalProperties: false, required: ["code", "message"], properties: { code: { type: "string", minLength: 1 }, message: { type: "string" } } } } }),
  typedFault: schemaKind({ type: "object", additionalProperties: false, required: ["origin", "code", "severity", "message", "scope", "retryable"], properties: {
    origin: { type: "string" }, code: { type: "string", minLength: 1 }, severity: { type: "string" }, message: { type: "string" }, scope: { type: "object" },
    span: { type: "object", additionalProperties: false, required: ["line", "column", "length"], properties: { line: { type: "integer", minimum: 0 }, column: { type: "integer", minimum: 0 }, length: { type: "integer", minimum: 0 } } },
    params: { type: "object", additionalProperties: { type: "string" } }, retryable: { type: "boolean" }, retainedProgress: { type: "object" },
  } }),
};

/** 🧯️ What the shell's canonical typed Fault page carries; foreign bytes remain app-owned output. */
function refusal(detail: string | TypedFault): Refusal {
  return kinds.typedFault(detail) ? { code: (detail as TypedFault).code, message: (detail as TypedFault).message } : { code: "interactive-job.app-owned-output", message: String(detail) };
}

/** 🔍️ The verdict of one script: its first terminal entry, or the budget refusal when it has none. */
function verdict(script: Entry[], cancelled: boolean): Verdict {
  if (cancelled) return { fault: { code: "interactive-job.cancelled" } };
  const index = script.findIndex((entry) => kinds.complete(entry) || kinds.cancelled(entry) || kinds.fault(entry) || kinds.refusal(entry));
  if (index < 0) return { fault: { code: "interactive-job.preview-budget" } };
  const entry = script[index]!;
  if (kinds.complete(entry)) return { steps: index + 1 };
  if (kinds.cancelled(entry)) return { fault: { code: "interactive-job.cancelled" } };
  if (kinds.refusal(entry)) return { fault: (entry as Readonly<{ refusal: Refusal }>).refusal };
  return { fault: refusal((entry as Readonly<{ fault: string | TypedFault }>).fault) };
}

/** ♻️ A pending original source releases its catalog alias before the shared close selector lets the catalog retire. */
function checkAgentPreviewCloseOrdering(): void {
  const source = readFileSync(new URL("../../🧵️instance/🏁️close-maintenance/🔒️close-ladder/🦀️.rs", import.meta.url), "utf8");
  const selector = source.slice(source.indexOf("fn close_rung_now"), source.indexOf("fn uncovered_close_frontier"));
  const override = /if matches!\(rung, CloseRung::(\w+)\) && self\.(original_typed_command)\.pending\(\) \{\s*return CloseRung::(\w+);/.exec(selector);
  assert(override, "the instance exposes its pending typed source before catalog retirement");
  assert(override.index < selector.indexOf("if !matches!"), "the original source precedes the late fallback");
  const quoteStart = source.indexOf("fn close_ladder_demand");
  const stepStart = source.indexOf("fn close_ladder_step");
  const quotes = source.slice(quoteStart, stepStart);
  const steps = source.slice(stepStart);
  assert.match(quotes, /match self\.close_rung_now\(\)/);
  assert.match(quotes, /self\.original_typed_command\.close_demands\(\)/);
  assert.match(steps, /match self\.shared\(\)\.close_rung_now\(\)/);
  assert.match(steps, /self\.original_typed_command\.close_step\(cx\)/);

  const shouldReturnAlias = schemaKind({ type: "object", required: ["rung", "original_typed_command"], properties: {
    rung: { const: override[1] }, [override[2]!]: { const: true },
  } });
  const cases = [
    { rung: "RetainedFields", original_typed_command: true, expected: "TypedOperations" },
    { rung: "RetainedFields", original_typed_command: false, expected: "RetainedFields" },
    { rung: "AgentPreview", original_typed_command: true, expected: "AgentPreview" },
  ];
  for (const state of cases) assert.equal(shouldReturnAlias(state) ? override[3] : state.rung, state.expected);
  const pending = { rung: "RetainedFields", original_typed_command: true };
  assert.equal(shouldReturnAlias(pending) ? override[3] : pending.rung, "TypedOperations");
  assert.equal(shouldReturnAlias({ ...pending, original_typed_command: false }) ? override[3] : pending.rung, "RetainedFields");
}

/** ⚖️ The AJV twin of the Rust law `app::agent_lane_preview_tests`: every case of the language-agnostic agent-lane preview fixture answered exactly as written. */
export function agentLanePreviewVerdictOracle(): number {
  checkAgentPreviewCloseOrdering();
  const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🤖️agent-lane-preview-verdicts.json", import.meta.url), "utf8")) as Fixture;
  assert(fixture.cases.length >= 9, "the fixture keeps every verdict's case");
  for (const { name, script, cancelled, cancelAfterTurns, verdict: expected } of fixture.cases) {
    const derived = verdict(script, cancelled === true || cancelAfterTurns !== undefined);
    if ("steps" in expected) assert.deepEqual(derived, expected, name);
    else {
      assert("fault" in derived, `${name}: expected a refusal`);
      assert.equal(derived.fault.code, expected.fault.code, name);
      if (expected.fault.message !== undefined) assert.equal(derived.fault.message, expected.fault.message, name);
    }
  }
  return fixture.cases.length;
}

type Publication = Readonly<{ carriedOps: number; documentOps: number; effects: unknown[]; windowConfigOps: number; extensionCalls: number; events: number; selectionWrites: number; tasks: number; presence: number; transient: number; windowTransient: number }>;
type Carriage = Readonly<{ why: string; lanes: string[]; presentation: string[]; held: string[]; viewLanes: string[]; interactionVerbs: string[]; cases: Readonly<{ name: string; publication: Publication; uncarried: string[]; verdict: "carried" | "noEffect" | "viewOnly" | "uncarried" }>[] }>;

/** 🏷️ One host-effect lane as a JSON Schema over the kernel `Effect`'s camelCase wire form: an object whose one key is a listed variant. */
const tagged = (...tags: string[]) => schemaKind({ type: "object", minProperties: 1, maxProperties: 1, propertyNames: { enum: tags } });

/** 📋️ A clipboard write rides the preview result as its payload, so it is no lane. */
const clipboardWrite = tagged("clipboardWrite");

/** 🚚️ Every named host-effect lane; an effect none of them matches is a host request. */
const effectLanes: Readonly<Record<string, (value: unknown) => boolean>> = {
  "a whole-document replacement": tagged("loadDocument"),
  "a file download": tagged("downloadMediaExport", "iconRenderExport", "videoRenderExport"),
  "a file request": tagged("requestFileOpen", "requestMediaFrames"),
  "a follow-up dispatch": tagged("dispatchAction"),
  "a dialog": tagged("openDialog"),
  "a notice": tagged("notify"),
  "a shell change": tagged("openWindow", "closeWindow", "setPanel", "navigate", "openExternalUrl", "spawnPluginInstance", "openPluginInstance", "setActiveUtility", "setActiveTool", "replayShellCommand"),
  "extension calls": tagged("invokeExtension"),
};

/** 🔢️ Every counted lane and the publication field that sizes it. */
const countedLanes: Readonly<Record<string, keyof Publication>> = {
  "extension calls": "extensionCalls",
  "app events": "events",
  "selection changes": "selectionWrites",
  "window configuration changes": "windowConfigOps",
  "follow-up tasks": "tasks",
  "presence changes": "presence",
  "transient state changes": "transient",
  "window transient state changes": "windowTransient",
};

const nonEmpty = schemaKind({ type: "integer", minimum: 1 });

/** 🕹️ A guest-emitted interaction verb: a dispatch-action or replay-shell-command effect naming one of `verbs`. */
const interactionVerb = (verbs: readonly string[]) =>
  schemaKind({
    type: "object",
    minProperties: 1,
    maxProperties: 1,
    anyOf: [
      { required: ["dispatchAction"], properties: { dispatchAction: { type: "object", required: ["action"], properties: { action: { enum: [...verbs] } } } } },
      { required: ["replayShellCommand"], properties: { replayShellCommand: { type: "object", required: ["actionId"], properties: { actionId: { enum: [...verbs] } } } } },
    ],
  });

/** 🚧️ The lanes of one publication an agent transaction cannot carry, each once, in the fixture's lane order; held lanes beside carried operations follow the commit and are not named. */
function uncarried(lanes: readonly string[], held: readonly string[], selects: (value: unknown) => boolean, publication: Publication): string[] {
  const found = new Set<string>();
  const replaces = publication.documentOps === 0 && publication.effects.filter(effectLanes["a whole-document replacement"]!).length === 1;
  const copies = publication.effects.some(clipboardWrite);
  for (const effect of publication.effects.filter((effect) => !clipboardWrite(effect) && !(replaces && effectLanes["a whole-document replacement"]!(effect)))) found.add(selects(effect) ? "selection changes" : (Object.keys(effectLanes).find((lane) => effectLanes[lane]!(effect)) ?? "a host request"));
  for (const [lane, key] of Object.entries(countedLanes)) if (nonEmpty(publication[key])) found.add(lane);
  const carries = replaces || copies || nonEmpty(publication.carriedOps);
  return lanes.filter((lane) => found.has(lane) && !(carries && held.includes(lane)));
}

/** ⚖️ The AJV twin of the Rust law `app::agent_lane_preview_tests::agent_lane_carriage_matches_the_language_agnostic_fixture`: every case of the language-agnostic carriage fixture answered exactly as written. */
export function agentLaneCarriageOracle(): number {
  const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🤖️agent-lane-carriage.json", import.meta.url), "utf8")) as Carriage;
  assert(fixture.cases.length >= 15, "the fixture keeps every lane family's case");
  const selects = interactionVerb(fixture.interactionVerbs);
  assert.equal(new Set(fixture.lanes).size, fixture.lanes.length, "every lane is named once");
  assert(fixture.presentation.every((lane) => fixture.lanes.includes(lane)), "every presentation lane is a named lane");
  for (const { name, publication, uncarried: expected, verdict } of fixture.cases) {
    const lanes = uncarried(fixture.lanes, fixture.held, selects, publication);
    assert.deepEqual(lanes, expected, name);
    const replaces = !nonEmpty(publication.documentOps) && publication.effects.filter(effectLanes["a whole-document replacement"]!).length === 1;
    const derived = lanes.length === 0 ? "carried" : !(nonEmpty(publication.carriedOps) || replaces || publication.effects.some(clipboardWrite)) && lanes.every((lane) => fixture.presentation.includes(lane)) ? "noEffect" : !nonEmpty(publication.documentOps) && !replaces && lanes.every((lane) => fixture.viewLanes.includes(lane)) ? "viewOnly" : "uncarried";
    assert.equal(derived, verdict, name);
  }
  return fixture.cases.length;
}

if (import.meta.main) console.log(`agent-lane-preview-verdict-oracle cases=${agentLanePreviewVerdictOracle()} agent-lane-carriage-oracle cases=${agentLaneCarriageOracle()}`);
