/** 🔣️ JSON transport of the page-condition and form-setting events: literal constants become intrinsic values. */
import { parseSchemaRecord } from "@semio-tech/framework/schema/record";
import { parseSettings, parseThanks, parseTheme, parseResults, parseWelcome } from "../../../../🧬️schema/📝️definition/🟦️.ts";
import type { ChangeFormSetting, FormSetting } from "../../../../🧬️schema/🧬️mutations/🔧change-form-setting/🦠️mutation/🟦️.ts";
import type { ChangeStepCondition } from "../../../../🧬️schema/🧬️mutations/🚦change-step-condition/🦠️mutation/🟦️.ts";
import { formsConditionJson, parseFormsJsonCondition } from "../../📸️snapshot/🔣️json/🟦️.ts";

/** 🚦️ Decode a `changeStepCondition` payload. */
export function parseFormsJsonChangeStepCondition(input: unknown): ChangeStepCondition {
  const row = parseSchemaRecord(input, ["mutation", "id", "newCondition", "expected"]);
  if (row.mutation !== "changeStepCondition" || typeof row.id !== "string") throw new Error("invalid step condition event");
  const condition = (value: unknown) => value == null ? null : parseFormsJsonCondition(value);
  return { id: row.id, newCondition: condition(row.newCondition), ...(row.expected == null ? {} : { expected: { value: condition(parseSchemaRecord(row.expected, ["value"]).value) } }) };
}

/** 🚦️ Project a page-condition event into JSON. */
export function formsChangeStepConditionJson(value: ChangeStepCondition): unknown {
  const condition = (item: ChangeStepCondition["newCondition"]) => item === null ? null : formsConditionJson(item);
  return { mutation: "changeStepCondition", id: value.id, newCondition: condition(value.newCondition), ...(value.expected == null ? {} : { expected: { value: condition(value.expected.value) } }) };
}

const settings: readonly string[] = ["description", "welcome", "thanks", "submitLabel", "showProgress", "review", "closed", "responseLimit", "showAnswers", "opensAt", "closesAt", "shuffleQuestions", "shuffleOptions", "results", "theme"];

function formSetting(setting: unknown, value: unknown): FormSetting {
  if (typeof setting !== "string" || !settings.includes(setting) || value === undefined) throw new Error("unknown form setting");
  if (value !== null) switch (setting) {
    case "description": if (typeof value !== "string") throw new Error("invalid form text"); break;
    case "welcome": parseWelcome(value); break;
    case "thanks": parseThanks(value); break;
    case "results": parseResults(value); break;
    case "theme": parseTheme(value); break;
    default: parseSettings({ [setting]: value });
  }
  return { setting, value } as FormSetting;
}

/** 🔧️ Decode a `changeFormSetting` payload through the closed record of the field it names. */
export function parseFormsJsonChangeFormSetting(input: unknown): ChangeFormSetting {
  const row = parseSchemaRecord(input, ["mutation", "setting", "value", "expected"]);
  if (row.mutation !== "changeFormSetting") throw new Error("invalid form setting event");
  const change = formSetting(row.setting, row.value);
  if (row.expected == null) return change;
  const expected = parseSchemaRecord(row.expected, ["setting", "value"]);
  if (expected.setting !== change.setting) throw new Error("expected holds another setting");
  return { ...change, expected: formSetting(expected.setting, expected.value) };
}
