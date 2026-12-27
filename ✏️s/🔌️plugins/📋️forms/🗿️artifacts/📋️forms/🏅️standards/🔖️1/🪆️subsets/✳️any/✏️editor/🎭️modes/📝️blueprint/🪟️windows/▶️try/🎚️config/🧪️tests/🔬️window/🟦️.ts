import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import { applyPatch, compare } from "fast-json-patch";
import { applyFormsTryWindowConfigMutation, type FormsTryWindowConfig, type FormsTryWindowConfigMutation } from "../../🧬️schema/🟦️.ts";
import { applyFormsTryWindowTransientMutation, type FormsTryWindowTransient } from "../../../🫧️transient/🧬️schema/🟦️.ts";

type Lease = {
  windowId: string;
  windowKindId: string;
  windowGeneration: number;
  documentGeneration: number;
};

type Fixture = {
  document: { bytes: string };
  windows: Record<"left" | "right", { lease: Lease; config: FormsTryWindowConfig; transient: FormsTryWindowTransient }>;
  leftMutations: {
    advance: FormsTryWindowConfigMutation;
    stage: { kind: "snapshot"; transient: FormsTryWindowTransient };
    resetConfig: FormsTryWindowConfigMutation;
    resetTransient: { kind: "snapshot"; transient: FormsTryWindowTransient };
  };
  continuations: Record<"left" | "right", Lease & Record<"appId" | "documentId" | "operationId", string> & { generation: number }>;
};

const here = fileURLToPath(new URL(".", import.meta.url));
const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🔬️window/🔣️.json", import.meta.url), "utf8")) as Fixture;
const configSchema = JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json", import.meta.url), "utf8"));
const transientSchema = JSON.parse(readFileSync(new URL("../../../🫧️transient/🧬️schema/🔣️.json", import.meta.url), "utf8"));

export function testFormsTryWindowOwnership(): void {
  assert(here.length > 0);
  const ajv = new Ajv({ strict: false, allErrors: true });
  const validateConfig = ajv.compile(configSchema);
  const validateTransient = ajv.compile(transientSchema);
  const viewSchema = JSON.parse(readFileSync(new URL("../../../🫧️transient/🧬️schema/🔣️view-value.json", import.meta.url), "utf8"));
  const validateView = ajv.compile(viewSchema);
  const capacity = JSON.parse(readFileSync(new URL("../../../../../../../🎮️commands/🎯️set-try-value/🧪️tests/🧫️fixtures/🔣️addresses.json", import.meta.url), "utf8")).ceilings as { entries: number; bytes: number; notice: { questionId: string; code: string; limit: string } };
  const fullEntries = Object.fromEntries(Array.from({ length: capacity.entries }, (_, index) => [`q${index}`, ["0"]]));
  assert(validateTransient({ tryValues: fullEntries, viewValues: {}, notice: capacity.notice }), JSON.stringify(validateTransient.errors));
  const raw = `"${"x".repeat(capacity.bytes - 3)}"`;
  const chunks = raw.match(/.{1,4096}/g)!;
  assert.equal(Buffer.byteLength("q") + Buffer.byteLength(raw), capacity.bytes);
  assert(validateTransient({ tryValues: { q: chunks }, viewValues: {}, notice: capacity.notice }), JSON.stringify(validateTransient.errors));
  for (const chunks of Object.values(fixture.leftMutations.stage.transient.viewValues)) assert(validateView(JSON.parse(chunks.join(""))), JSON.stringify(validateView.errors));
  for (const window of Object.values(fixture.windows)) {
    assert(validateConfig(window.config), JSON.stringify(validateConfig.errors));
    assert(validateTransient(window.transient), JSON.stringify(validateTransient.errors));
  }

  const documentBefore = structuredClone(fixture.document);
  const rightBefore = structuredClone(fixture.windows.right);
  const left = structuredClone(fixture.windows.left);
  const advanced = applyFormsTryWindowConfigMutation(left.config, fixture.leftMutations.advance);
  const staged = applyFormsTryWindowTransientMutation(left.transient, fixture.leftMutations.stage);

  const leftConfigPatch = compare(left.config, advanced);
  const leftTransientPatch = compare(left.transient, staged);
  left.config = applyPatch(structuredClone(left.config), leftConfigPatch, true, false).newDocument;
  left.transient = applyPatch(structuredClone(left.transient), leftTransientPatch, true, false).newDocument;
  assert.deepEqual(left.config, { currentStepIndex: 1 });
  assert.deepEqual(left.transient, { tryValues: { "left-answer": ["\"Ada\""], "pet#filter": ["\"actual answer\""] }, viewValues: { pet: ["{\"filter\":\"search\"}"] }, notice: null });
  assert.deepEqual(fixture.windows.right, rightBefore);
  assert.deepEqual(fixture.document, documentBefore);

  const reloadedConfig = JSON.parse(JSON.stringify(left.config)) as FormsTryWindowConfig;
  assert(validateConfig(reloadedConfig), JSON.stringify(validateConfig.errors));
  assert.deepEqual(reloadedConfig, advanced);
  assert.notDeepEqual(fixture.continuations.left, fixture.continuations.right);
  assert.notEqual(fixture.continuations.left.windowId, fixture.continuations.right.windowId);
  assert.notEqual(fixture.continuations.left.windowGeneration, fixture.continuations.right.windowGeneration);

  left.config = applyFormsTryWindowConfigMutation(left.config, fixture.leftMutations.resetConfig);
  left.transient = applyFormsTryWindowTransientMutation(left.transient, fixture.leftMutations.resetTransient);
  assert.deepEqual(left.config, { currentStepIndex: 0 });
  assert.deepEqual(left.transient, { tryValues: {}, viewValues: {}, notice: null });
  assert.deepEqual(fixture.windows.right, rightBefore);
  assert.deepEqual(fixture.document, documentBefore);
}

if (import.meta.main) {
  testFormsTryWindowOwnership();
  console.log("forms-try-window-ownership ajv=valid json-patch=valid two-window-isolation=valid reload=valid reset=valid");
}
