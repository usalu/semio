import {applyAnswer} from "../../✍️answering/🟦️.ts";
import {parseFormsJsonValue} from "../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
import type { DslValue, FormExpr, FormQuestion } from "../../🧬️schema/🧱️form-model/🟦️.ts";
import{parseFormsValue,formsValueNumber}from"../../🧬️schema/🌱️value/🟦️.ts";
import{parseFormsDefinition,isScorable,parseCorrect,FORMS_MAX_POINTS}from"../../🧬️schema/📝️definition/🟦️.ts";
import{parseFormula}from"../../🧬️schema/📝️definition/🧮️formula/🟦️.ts";

import { bulkOptions } from "./🧰️edits/🟦️.ts";
import { parseCondition } from "../../🧬️schema/📝️definition/🟦️.ts";

/** ✏️ Returns a validated field edit and leaves the source question untouched. */
export function patchQuestion(question: FormQuestion, field: string, value: unknown): FormQuestion {
  let next = parseFormsDefinition({steps:[{id:"step",title:"",blocks:[question]}]}).steps[0]!.blocks[0]!;
  const optionalText = ["description", "placeholder", "text", "unit", "schema", "src", "accept", "exampleId"] as const;
  if (field === "label") {
    if (typeof value !== "string") throw new Error("invalid-value");
    next.label = value;
  } else if (field === "kind") {
    if (typeof value !== "string" || !value.trim()) throw new Error("invalid-value");
    if (value !== question.kind) {
      next = defaultQuestionForKind(value, question.id);
      next.label = question.label;
      if(question.description!==undefined)next.description=question.description;if(question.required!==undefined)next.required=question.required;if(question.condition!==undefined)next.condition=parseCondition(question.condition);
    }
  } else if ((optionalText as readonly string[]).includes(field)) {
    if (value !== null && typeof value !== "string") throw new Error("invalid-value");
    const key = field as typeof optionalText[number];
    if (value === null) delete next[key]; else next[key] = value as string;
  } else if (field === "allowOther") {
    if (!["single", "multi"].includes(next.kind) || typeof value !== "boolean") throw new Error("invalid-value");
    if (value) next.allowOther = true; else delete next.allowOther;
  } else if (field === "appearance" || field === "alt") {
    if (value !== null && typeof value !== "string") throw new Error("invalid-value");
    if (value && field === "appearance" && !appearances(next.kind).includes(value)) throw new Error("invalid-value");
    if (value) next[field] = value; else delete next[field];
  } else if (field === "optionLines" || field === "rowLines") {
    if (typeof value !== "string" || !(field === "rowLines" ? ["matrix"] : ["single", "multi", "ranking", "matrix", "scale"]).includes(next.kind)) throw new Error("invalid-value");
    const key = field === "rowLines" ? "rows" : "options";
    let lines;
    try { lines = bulkOptions(next[key] ?? [], value); } catch (error) { throw new Error((error as Error).message.split(".").at(-1)); }
    next[key] = lines;
    if (key === "options") retainDefault(next, new Set(lines.map(option => option.value)));
  } else if (field.startsWith("rules.")) {
    const rules = patchRules(next.rules, field.slice("rules.".length), value);
    if (rules) next.rules = rules; else delete next.rules;
  } else if (field === "required") {
    if (typeof value !== "boolean") throw new Error("invalid-value");
    next.required = value;
  } else if (field === "min" || field === "max" || field === "step") {
    if (value === null || value === "") delete next[field];
    else if (typeof value === "number" && Number.isFinite(value)) next[field] = value;
    else throw new Error("invalid-value");
  } else if (field === "default") {
    if (value === null) delete next.default;
    else {
      let intrinsic=parseFormsValue(value);
      if (["number", "slider", "rating", "scale"].includes(next.kind) && intrinsic.kind === "text") {
        const edit=applyAnswer(next,null,{value:intrinsic.value});
        if (!("value" in edit)) throw new Error("invalid-value");
        intrinsic=parseFormsJsonValue(edit.value);
        if (intrinsic.kind === "null") { delete next.default; return next; }
      }
      const number=formsValueNumber(intrinsic);
      if (["number", "slider", "rating", "scale"].includes(next.kind) && (number===undefined||!Number.isFinite(number))) throw new Error("invalid-value");
      if (next.kind === "boolean" && intrinsic.kind!=="boolean") throw new Error("invalid-value");
      if (["text", "longText", "email", "url", "phone", "date", "time", "dateTime", "color", "single"].includes(next.kind) && intrinsic.kind!=="text") throw new Error("invalid-value");
      if (next.kind === "multi" && (intrinsic.kind!=="array"||intrinsic.items.some(item=>item.kind!=="text"))) throw new Error("invalid-value");
      next.default = intrinsic;
    }
  } else if (field === "expression") {
    if (next.kind !== "calculated" || value !== null && typeof value !== "string") throw new Error("invalid-value");
    if (!value?.trim()) delete next.expression;
    else { const expression = parseFormula(value); if (!expression) throw new Error("invalid-value"); next.expression = expression; }
  } else if (field === "score.points") {
    const points = value === null || value === "" ? 0 : Number(value);
    if (!isScorable(next.kind) || !Number.isInteger(points) || points < 0 || points > FORMS_MAX_POINTS) throw new Error("invalid-value");
    if (points === 0) delete next.score; else next.score = { points, correct: next.score?.correct ?? { kind: "null" } };
  } else if (field === "score.correct") {
    const correct = isScorable(next.kind) && typeof value === "string" ? parseCorrect(next, value) : undefined;
    if (!correct) throw new Error("invalid-value");
    next.score = { points: next.score?.points ?? 1, correct };
  } else if (field === "condition") {
    if (value === null) delete next.condition; else { try { next.condition = parseCondition(value); } catch { throw new Error("invalid-condition"); } }
  } else if (field === "params") {
    if (value === null) delete next.params;
    else{let params;try{params=parseFormsValue(value);}catch{throw Error("invalid-value");}if(params.kind!=="object")throw Error("invalid-value");next.params=params;}
  } else throw new Error("unknown-field");
  if (next.min !== undefined && next.max !== undefined && next.min > next.max || next.step !== undefined && next.step <= 0) throw new Error("invalid-range");
  return next;
}

/** 🎨️ The appearances a kind offers; the first is what an absent value means. */
export function appearances(kind: string): readonly string[] {
  switch (kind) {
    case "single": return ["menu", "list", "buttons", "images"];
    case "multi": return ["list", "buttons", "images"];
    case "rating": return ["star", "heart", "number"];
    default: return [];
  }
}

function retainDefault(question: FormQuestion, known: ReadonlySet<string>): void {
  if (question.default?.kind === "array") question.default = { kind: "array", items: question.default.items.filter(item => item.kind === "text" && known.has(item.value)) };
  else if (question.default && !(question.default.kind === "text" && known.has(question.default.value))) delete question.default;
}

/** 📏️ Changes one validation rule; a record without any rule is absent. */
function patchRules(current: FormQuestion["rules"], field: string, value: unknown): FormQuestion["rules"] {
  const counts = ["minLength", "maxLength", "minSelected", "maxSelected"], texts = ["pattern", "earliest", "latest", "message"];
  const rules: Record<string, unknown> = { ...current };
  if (!counts.includes(field) && !texts.includes(field)) throw new Error("unknown-field");
  if (value === null || value === "") delete rules[field];
  else if (counts.includes(field)) {
    const number = typeof value === "string" ? Number(value.trim()) : value;
    if (typeof number !== "number" || !Number.isInteger(number) || number < 0 || number > 0xffffffff) throw new Error("invalid-value");
    rules[field] = number;
  } else if (typeof value === "string") rules[field] = value;
  else throw new Error("invalid-value");
  const inverted = (low: string, high: string) => rules[low] !== undefined && rules[high] !== undefined && (rules[low] as number) > (rules[high] as number);
  if (inverted("minLength", "maxLength") || inverted("minSelected", "maxSelected")) throw new Error("invalid-range");
  return Object.keys(rules).length ? rules as FormQuestion["rules"] : undefined;
}

const GERMAN_SEEDS: Readonly<Record<string, string>> = { "Enter text": "Text eingeben", "Long Text": "Langtext", "Enter long text": "Längeren Text eingeben", "Email": "E-Mail", "Web Address": "Webadresse", "Phone": "Telefon", "Number": "Zahl", "Slider": "Schieberegler", "Yes or No": "Ja oder Nein", "Single Select": "Einzelauswahl", "Multi Select": "Mehrfachauswahl", "Ranking": "Rangfolge", "Rating": "Bewertung", "Scale": "Skala", "Calculated": "Berechnet", "Note": "Notiz", "Informational note": "Hinweistext", "Date": "Datum", "Time": "Uhrzeit", "Date and Time": "Datum und Uhrzeit", "Signature": "Unterschrift", "Color": "Farbe", "Image": "Bild", "File": "Datei", "Vector": "Vektor", "Low": "Niedrig", "High": "Hoch", "Row A": "Zeile A", "Row B": "Zeile B", "Inputs": "Angaben" };

/** 🗣️ A seeded text in German; anything the seeds do not contain stays as it is. */
export const localizedSeed = (text: string, german: boolean): string => (german && Object.hasOwn(GERMAN_SEEDS, text) ? GERMAN_SEEDS[text]! : text);

/** 🌍️ A freshly seeded question in the author's language. */
export function localizeSeedQuestion(question: FormQuestion, german: boolean): FormQuestion {
  const localized = { ...question, label: localizedSeed(question.label, german) };
  if (question.placeholder !== undefined) localized.placeholder = localizedSeed(question.placeholder, german);
  if (question.text !== undefined) localized.text = localizedSeed(question.text, german);
  if (question.options) localized.options = question.options.map((option) => ({ ...option, label: localizedSeed(option.label, german) }));
  if (question.rows) localized.rows = question.rows.map((row) => ({ ...row, label: localizedSeed(row.label, german) }));
  return localized;
}

/** 🌱️ Initializes the built-in field contracts shared with the Rust authoring commands. */
export function defaultQuestionForKind(kind: string, id: string): FormQuestion {
  const question: FormQuestion = { id, kind, label: kind };
  const choices = (...labels: string[]) => labels.map((label, at) => ({ value: ["a", "b", "c"][at]!, label }));
  switch (kind) {
    case "text": return { ...question, label: "Text", placeholder: "Enter text" };
    case "longText": return { ...question, label: "Long Text", placeholder: "Enter long text" };
    case "email": return { ...question, label: "Email", placeholder: "name@example.com" };
    case "url": return { ...question, label: "Web Address", placeholder: "https://example.com" };
    case "phone": return { ...question, label: "Phone", placeholder: "+41 00 000 00 00" };
    case "number": case "slider": return { ...question, label: kind === "number" ? "Number" : "Slider", min: 0, max: 100, step: 1 };
    case "boolean": return { ...question, label: "Boolean" };
    case "single": case "multi": return { ...question, label: kind === "single" ? "Single Select" : "Multi Select", options: choices("Option A", "Option B") };
    case "ranking": return { ...question, label: "Ranking", options: choices("Option A", "Option B", "Option C") };
    case "matrix": return { ...question, label: "Matrix", options: choices("Option A", "Option B", "Option C"), rows: choices("Row A", "Row B") };
    case "rating": return { ...question, label: "Rating", max: 5 };
    case "scale": return { ...question, label: "Scale", min: 0, max: 10, options: choices("Low", "High") };
    case "note": return { ...question, label: "Note", text: "Informational note" };
    case "calculated": return { ...question, label: "Calculated" };
    case "date": return { ...question, label: "Date" };
    case "time": return { ...question, label: "Time" };
    case "dateTime": return { ...question, label: "Date and Time" };
    case "signature": return { ...question, label: "Signature" };
    case "color": return { ...question, label: "Color" };
    case "image": return { ...question, label: "Image" };
    case "file": return { ...question, label: "File" };
    case "vector": return { ...question, label: "Vector", schema: "vec3", step: 0.1, fields: ["x", "y", "z"].map(key => ({ key, label: key.toUpperCase(), value: 0 })) };
    default: return question;
  }
}

/** 🔘️ Edits choices and their selected defaults as one atomic document change. */
export function patchChoice(question: FormQuestion, edit: { option: string; field: string; value: unknown }): FormQuestion {
  const next = parseFormsDefinition({steps:[{id:"step",title:"",blocks:[question]}]}).steps[0]!.blocks[0]!;
  const option = next.options?.find(option => option.value === edit.option);
  if (!option) return next;
  const rename = (replacement: string | undefined): void => {
    if (next.kind === "single" && next.default?.kind==="text"&&next.default.value===edit.option) {
      if (replacement === undefined) delete next.default; else next.default = {kind:"text",value:replacement};
    }
    if (next.kind === "multi" && next.default?.kind==="array") next.default = {kind:"array",items:next.default.items.flatMap(value=>value.kind==="text"&&value.value===edit.option?replacement===undefined?[]:[{kind:"text"as const,value:replacement}]:[value])};
  };
  switch (edit.field) {
    case "label": if (typeof edit.value !== "string") throw new Error("invalid-value"); option.label = edit.value; break;
    case "value":
      if (typeof edit.value !== "string" || !edit.value.trim()) throw new Error("invalid-value");
      if (next.options!.some(other => other !== option && other.value === edit.value)) throw new Error("duplicate-option");
      option.value = edit.value; rename(edit.value); break;
    case "remove": next.options = next.options!.filter(option => option.value !== edit.option); rename(undefined); break;
    case "src":
      if (edit.value !== null && typeof edit.value !== "string") throw new Error("invalid-value");
      if (edit.value) option.src = edit.value; else delete option.src;
      break;
    case "up": case "down": {
      const at = next.options!.indexOf(option), to = edit.field === "up" ? at - 1 : at + 1;
      if (to >= 0 && to < next.options!.length) [next.options![at], next.options![to]] = [next.options![to]!, option];
      break;
    }
    case "default":
      if (next.kind !== "multi" || typeof edit.value !== "boolean") throw new Error("invalid-value");
      const selected = new Set(next.default?.kind==="array"?next.default.items.flatMap(value=>value.kind==="text"?[value.value]:[]):[]);
      if (edit.value) selected.add(edit.option); else selected.delete(edit.option);
      next.default = {kind:"array",items:next.options!.filter(option => selected.has(option.value)).map(option => ({kind:"text"as const,value:option.value}))}; break;
    default: throw new Error("unknown-field");
  }
  return next;
}
