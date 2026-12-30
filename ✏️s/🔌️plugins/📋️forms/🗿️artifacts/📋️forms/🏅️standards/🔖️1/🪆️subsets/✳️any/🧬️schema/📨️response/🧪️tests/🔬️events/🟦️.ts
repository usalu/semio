import {parseFormsJsonResponse,formsResponseJson,parseFormsJsonDefinition,parseFormsJsonValue} from "../../../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
import assert from "node:assert/strict";
import { applyPatch, compare } from "fast-json-patch";
import fixture from "../../../../🧪️tests/🧫️fixtures/📨️response/🔣️events.json";
import timestamps from "../../../../🧪️tests/🧫️fixtures/📨️response/🔣️timestamps.json";
import responseSchema from "../../🔣️.json";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import driftFixture from "../../../../🧪️tests/🧫️fixtures/📨️response/🔣️drift.json";
import { parseFormsResponse, applyResponseEvent, inverseResponseEvent, answerDrift, type FormsResponseEvent } from "../../🟦️.ts";

/** 📨️ Submission, retraction and undo share fixtures and independent JSON Patch outcomes. */
export function testFormsResponses(): void {
  for (const item of fixture.cases) {
    const raw=item.event,settings=(item as {settings?:{closed?:boolean;responseLimit?:number;opensAt?:string;closesAt?:string}}).settings;const event:FormsResponseEvent=raw.mutation==="commitResponse"?{...raw,response:parseFormsJsonResponse(raw.response)}as FormsResponseEvent:raw as FormsResponseEvent;const before=item.before.map(parseFormsJsonResponse);
    if ("error" in item) assert.throws(() => applyResponseEvent(before, event, settings), { message: item.error }, item.name);
    else {
      const actual = applyResponseEvent(before, event, settings);
      assert.deepEqual(actual.map(formsResponseJson), item.after, item.name);
      assert.deepEqual(actual.map(formsResponseJson), applyPatch(structuredClone(item.before), compare(item.before, item.after)).newDocument, item.name);
      assert.deepEqual(inverseResponseEvent(before, event).reduce((rows, undo) => applyResponseEvent(rows, undo, settings), actual).map(formsResponseJson), item.before, item.name);
    }
  }
  const validate = semioSchemaAjvV1().compile(responseSchema);
  for (const item of timestamps.cases) {
    const response = { id: "response-a", submittedAt: item.submittedAt, definitionVersion: "revision-a", answers: [] };
    assert.equal(validate(response), item.valid, item.name);
    if (item.valid) assert.deepEqual(parseFormsResponse(response), response, item.name);
    else assert.throws(() => parseFormsResponse(response), item.name);
  }
}

/** 🧭️ A form that moved while it was filled in is reported before submitting. */
export function testFormsAnswerDrift(): void {
  for (const item of driftFixture.cases) {
    const values = Object.fromEntries(Object.entries(item.values).map(([key, value]) => [key, parseFormsJsonValue(value)]));
    assert.deepEqual(answerDrift(parseFormsJsonDefinition(item.seen), parseFormsJsonDefinition(item.current), values), item.drift, item.name);
  }
}

/** ✅️ Submission validates every step and snapshots only visible answer fields. */
export async function testFormsSubmission(): Promise<void> {
  const { prepareResponse } = await import("../../🟦️.ts");
  const { default: input } = await import("../../../../🧪️tests/🧫️fixtures/📨️response/🔣️submission.json");
  const { default: responseSchema } = await import("../../🔣️.json");
  const validate = semioSchemaAjvV1().compile(responseSchema);
  const { default: vectors } = await import("../../../../🧪️tests/🧫️fixtures/📨️response/🔣️vector-submission.json");
  for (const corpus of [input, vectors]) for (const test of corpus.cases) {
    const result = prepareResponse(parseFormsJsonDefinition(corpus.definition), Object.fromEntries(Object.entries(test.values).map(([key,value])=>[key,parseFormsJsonValue(value)])), corpus.metadata);
    assert.deepEqual({...result,response:result.response?formsResponseJson(result.response):null}, test.expected, test.name);
    if (result.response) {
      const json = formsResponseJson(result.response);
      assert.equal(validate(json), true, test.name);
      assert.deepEqual(formsResponseJson(parseFormsJsonResponse(JSON.parse(JSON.stringify(json)))), json, test.name);
    }
  }
}
