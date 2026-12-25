import type { FormStep } from "../../../🧬️schema/🧱️form-model/🟦️.ts";
import type { FormsInspection } from "./🧬️schema/🟦️.ts";
import { isScorable } from "../../../🧬️schema/📝️definition/🟦️.ts";

/** 🎛️ Ordered property vocabulary for built-in and contributed questions. */
export function questionFields(kind: string): string[] {
  const fields = ["label", "kind", "description", "required"];
  switch (kind) {
    case "text": case "longText": case "email": case "url": case "phone": fields.push("placeholder", "default", "rules.minLength", "rules.maxLength", "rules.pattern", "rules.message"); break;
    case "number": case "slider": fields.push("default", "min", "max", "step", "unit", "rules.message"); break;
    case "boolean": case "color": fields.push("default"); break;
    case "date": case "time": case "dateTime": fields.push("default", "rules.earliest", "rules.latest", "rules.message"); break;
    case "single": fields.push("default", "appearance", "allowOther", "options", "optionLines"); break;
    case "multi": fields.push("default", "appearance", "allowOther", "rules.minSelected", "rules.maxSelected", "rules.message", "options", "optionLines"); break;
    case "rating": fields.push("appearance", "max"); break;
    case "scale": fields.push("min", "max", "options", "optionLines"); break;
    case "ranking": fields.push("options", "optionLines"); break;
    case "matrix": fields.push("rowLines", "options", "optionLines"); break;
    case "signature": break;
    case "vector": fields.push("schema", "step", "fields"); break;
    case "note": fields.push("text"); break;
    case "image": fields.push("src", "alt"); break;
    case "file": fields.push("accept"); break;
    case "calculated": fields.splice(fields.indexOf("required"), 1); fields.push("expression", "unit"); break;
    default: fields.push("exampleId", "params"); break;
  }
  if (isScorable(kind)) fields.push("score.points", "score.correct");
  return [...fields, "condition"];
}

/** 🧭️ Resolves stale, transitive and multiple selections in document order. */
export function inspectionModel(steps: readonly FormStep[], selected: readonly string[]): FormsInspection {
  const ids = new Set(selected);
  const step = steps.find(item => ids.has(`step:${item.id}`));
  if (step) return { scope: "step", ids: [step.id], fields: ["title", "description"] };
  const questions = steps.flatMap(item => item.blocks).filter(item => ids.has(item.id));
  if (!questions.length) return { scope: "form", ids: [], fields: ["title"] };
  return {
    scope: "question",
    ids: questions.map(item => item.id),
    fields: questionFields(questions[0].kind).filter(field => questions.every(item => questionFields(item.kind).includes(field))),
  };
}
