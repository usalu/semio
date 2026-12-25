/** 🎛️ `change-block-field` payload — mirrors Rust `ChangeBlockField` + `BlockField` (`../🦀️.rs`): the absolute set of ONE
 * field of one question, on the wire `{mutation: "changeBlockField", blockId, field, value}` (`value: null` clears an
 * optional field). Schema: `../🧬️schema/🔣️.json`; design §17.1 of ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING. */
import{parseCondition,parseQuestionRules,parseQuestionScore}from"../../../📝️definition/🟦️.ts";
import{parseFormsValue,formsValueEqual,formsValueNumber}from"../../../🌱️value/🟦️.ts";
import type { DslValue, FormExpr, FormQuestion, FormQuestionOption, FormQuestionRules, FormQuestionScore, FormVectorField } from "../../../🧱️form-model/🟦️.ts";

export const BLOCK_TEXT_FIELDS = ["description", "placeholder", "text", "unit", "schema", "src", "accept", "exampleId", "appearance", "alt"] as const;
export const BLOCK_NUMBER_FIELDS = ["min", "max", "step"] as const;
export const BLOCK_FIELDS = ["label", ...BLOCK_TEXT_FIELDS, "required", ...BLOCK_NUMBER_FIELDS, "default", "params", "condition", "options", "fields", "rules", "allowOther", "rows", "expression", "score"] as const;

export type BlockFieldName = (typeof BLOCK_FIELDS)[number];
export type BlockField =
  | { field: "label"; value: string }
  | { field: (typeof BLOCK_TEXT_FIELDS)[number]; value: string | null }
  | { field: "required" | "allowOther"; value: boolean | null }
  | { field: "rules"; value: FormQuestionRules | null }
  | { field: (typeof BLOCK_NUMBER_FIELDS)[number]; value: number | null }
  | { field: "default"; value: DslValue | null }
  | { field: "params"; value: Extract<DslValue,{kind:"object"}> | null }
  | { field: "condition" | "expression"; value: FormExpr | null }
  | { field: "score"; value: FormQuestionScore | null }
  | { field: "options" | "rows"; value: FormQuestionOption[] | null }
  | { field: "fields"; value: FormVectorField[] | null };
export type ChangeBlockField = { blockId: string; expected?: BlockField | null } & BlockField;

/** 🚨️ A refusal the leaf raises against a question: Error `target-missing`, Fatal `invariant` / `duplicate-id`, or the
 * Warning `no-op` of a value the question already holds. */
export interface BlockFieldDiagnostic {
  readonly code: "mutation.target-mismatch" | "mutation.target-missing" | "mutation.no-op" | "mutation.invariant" | "mutation.duplicate-id";
  readonly path?: string[];
}

const isObject = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);
const fail = (at: string, message: string): never => {
  throw new TypeError(`${at}: ${message}`);
};

/** 🧮️ Reads one condition expression exactly as `📝️definition/🔣️.json#/$defs/Expression` admits it. */
export function parseFormExpr(value:unknown,at="$"):FormExpr{return parseCondition(value);}

/** 📥️ Reads a `change-block-field` wire payload exactly as the leaf schema admits it. */
export function parseChangeBlockField(value: unknown, at = "$"): ChangeBlockField {
  const change = parseBlockFieldChange(value, at);
  const expected = isObject(value) ? value.expected : undefined;
  if (expected === undefined || expected === null) return change;
  if (!isObject(expected) || expected.field !== change.field) return fail(`${at}.expected`, "holds the same field");
  const { blockId: _, ...held } = parseBlockFieldChange({ mutation: "changeBlockField", blockId: change.blockId, ...expected }, `${at}.expected`);
  return { ...change, expected: held as BlockField };
}

function parseBlockFieldChange(value: unknown, at: string): ChangeBlockField {
  if (!isObject(value)) return fail(at, "a change-block-field is an object");
  const { mutation, blockId, field, value: fieldValue, expected, ...rest } = value;
  if (Object.keys(rest).length > 0) fail(at, `unknown member ${Object.keys(rest)[0]}`);
  if (mutation !== "changeBlockField") fail(`${at}.mutation`, "is changeBlockField");
  if (typeof blockId !== "string" || blockId === "") return fail(`${at}.blockId`, "is a non-empty question id");
  if (!("value" in value)) fail(`${at}.value`, "is required");
  const where = `${at}.value`;
  const nullable = <T>(read: (item: unknown) => T) => (fieldValue === null ? null : read(fieldValue));
  const text = (item: unknown): string => (typeof item === "string" ? item : fail(where, "is a string"));
  const number = (item: unknown): number => (typeof item === "number" && Number.isFinite(item) ? item : fail(where, "is a finite number"));
  const list = <T>(item: unknown, read: (entry: Record<string, unknown>, index: number) => T): T[] => (Array.isArray(item) ? item.map((entry, index) => (isObject(entry) ? read(entry, index) : fail(`${where}[${index}]`, "is an object"))) : fail(where, "is an array"));
  switch (field) {
    case "label":
      return { blockId, field, value: text(fieldValue) };
    case "description":
    case "placeholder":
    case "text":
    case "unit":
    case "schema":
    case "src":
    case "accept":
    case "exampleId":
    case "appearance":
    case "alt":
      return { blockId, field, value: nullable(text) };
    case "required":
    case "allowOther":
      return { blockId, field, value: nullable((item) => (typeof item === "boolean" ? item : fail(where, "is a boolean"))) };
    case "min":
    case "max":
      return { blockId, field, value: nullable(number) };
    case "step":
      return { blockId, field, value: nullable((item) => (number(item) > 0 ? (item as number) : fail(where, "is greater than zero"))) };
    case "default":
      return { blockId, field, value: nullable(parseFormsValue) };
    case "params":
      return { blockId, field, value: nullable((item) => (()=>{const value=parseFormsValue(item);return value.kind==="object"?value:fail(where,"is an intrinsic object");})()) };
    case "condition":
    case "expression":
      return { blockId, field, value: nullable((item) => parseFormExpr(item, where)) };
    case "score":
      return { blockId, field, value: nullable(parseQuestionScore) };
    case "rules":
      return { blockId, field, value: nullable(parseQuestionRules) };
    case "options":
    case "rows":
      return { blockId, field, value: nullable((item) => list(item, (entry, index) => { const { value, label, src, ...extra } = entry; if (typeof value !== "string" || value === "" || typeof label !== "string" || src !== undefined && typeof src !== "string" || Object.keys(extra).length > 0) return fail(`${where}[${index}]`, "is {value, label, src?}"); return { value, label, ...(src === undefined ? {} : { src }) }; })) };
    case "fields":
      return {
        blockId,
        field,
        value: nullable((item) =>
          list(item, (entry, index) => {
            const { key, label, value: component, ...extra } = entry;
            if (typeof key !== "string" || key === "" || Object.keys(extra).length > 0 || (label !== undefined && typeof label !== "string") || (component !== undefined && (typeof component !== "number" || !Number.isFinite(component)))) return fail(`${where}[${index}]`, "is {key, label?, value?}");
            return { key, ...(label === undefined ? {} : { label: label as string }), ...(component === undefined ? {} : { value: component as number }) };
          }),
        ),
      };
    default:
      return fail(`${at}.field`, `is one of ${BLOCK_FIELDS.join(", ")}`);
  }
}

/** 🔎️ The same field as `question` holds it now — what an undo restores (`null` for an absent optional field). */
export function readBlockField(question: FormQuestion, field: BlockFieldName): BlockField {
  const held = (question as unknown as Record<string, unknown>)[field];
  return { field, value: (held === undefined ? (field === "label" ? "" : null) : held) as never } as BlockField;
}

/** ✏️ `question` with `change`'s field set; `null` removes an optional field like the Rust projection skips `None`. */
export function applyBlockField(question: FormQuestion, change: BlockField): FormQuestion {
  const next = { ...question } as unknown as Record<string, unknown>;
  if (change.value === null) delete next[change.field];
  else next[change.field] = change.value;
  return next as unknown as FormQuestion;
}

function sameField(left:BlockField,right:BlockField):boolean{
 if(left.field!==right.field)return false;if(left.value===null||right.value===null)return left.value===right.value;
 switch(left.field){case"rules":{const other=right.value as unknown as Record<string,unknown>,own=left.value as unknown as Record<string,unknown>;return Object.keys(own).length===Object.keys(other).length&&Object.entries(own).every(([key,value])=>other[key]===value);}case"default":case"params":return formsValueEqual(left.value,right.value as DslValue);case"score":{const other=right.value as FormQuestionScore;return left.value.points===other.points&&formsValueEqual(left.value.correct,other.correct);}case"condition":case"expression":{const pending:[FormExpr,FormExpr][]=[[left.value,right.value as FormExpr]];while(pending.length){const[a,b]=pending.pop()!;if(a.kind!==b.kind)return false;switch(a.kind){case"const":if(b.kind!=="const"||!formsValueEqual(a.value,b.value))return false;break;case"var":if(b.kind!=="var"||a.name!==b.name)return false;break;case"eq":case"greater":case"less":case"contains":case"add":case"subtract":case"multiply":case"divide":if(b.kind!==a.kind)return false;pending.push([a.left,b.left],[a.right,b.right]);break;case"truthy":case"not":if(b.kind!==a.kind)return false;pending.push([a.expr,b.expr]);break;case"and":case"or":case"concat":if(b.kind!==a.kind||a.items.length!==b.items.length)return false;for(let i=0;i<a.items.length;i++)pending.push([a.items[i]!,b.items[i]!]);break;}}return true;}case"options":case"rows":{const other=right.value as FormQuestionOption[];return left.value.length===other.length&&left.value.every((item,i)=>item.value===other[i]!.value&&item.label===other[i]!.label&&item.src===other[i]!.src);}case"fields":{const other=right.value as FormVectorField[];return left.value.length===other.length&&left.value.every((item,i)=>item.key===other[i]!.key&&item.label===other[i]!.label&&item.value===other[i]!.value);}default:return left.value===right.value;}
}

/** 🛡️ The Fatal refusal of `next` (the question with `change` set), mirroring the Rust diff's invariants. */
export function blockFieldRefusal(next: FormQuestion, change: BlockField): BlockFieldDiagnostic["code"] | undefined {
  const unique = (ids: string[]): BlockFieldDiagnostic["code"] | undefined => (ids.some((id) => id === "") ? "mutation.invariant" : new Set(ids).size !== ids.length ? "mutation.duplicate-id" : undefined);
  switch (change.field) {
    case "min":
    case "max":
      return next.min !== undefined && next.max !== undefined && next.min > next.max ? "mutation.invariant" : undefined;
    case "step":
      return change.value !== null && !(change.value > 0) ? "mutation.invariant" : undefined;
    case "default": {
      const value = change.value;
      if (value === null) return undefined;
      const fits = ["number", "slider", "rating", "scale"].includes(next.kind) ? formsValueNumber(value)!==undefined && Number.isFinite(formsValueNumber(value)) : next.kind === "boolean" ? value.kind === "boolean" : ["text", "longText", "date", "color", "email", "url", "phone", "time", "dateTime"].includes(next.kind) ? value.kind === "text" : next.kind === "single" ? value.kind === "text" || next.allowOther === true && value.kind === "object" : next.kind === "ranking" ? value.kind === "array" && value.items.every((item) => item.kind === "text") : next.kind === "multi" ? value.kind === "array" && value.items.every((item) => item.kind === "text") : true;
      return fits ? undefined : "mutation.invariant";
    }
    case "options":
    case "rows":
      return change.value === null ? undefined : unique(change.value.map((option) => option.value));
    case "fields":
      return change.value === null ? undefined : unique(change.value.map((entry) => entry.key));
    default:
      return undefined;
  }
}

/** 🚦️ What the leaf answers against `questions` (every question of every step): its diagnostic, or `undefined` when it
 * applies — the TS twin of the Rust diff's outcome classes. */
export function diagnoseChangeBlockField(questions: readonly FormQuestion[], change: ChangeBlockField): BlockFieldDiagnostic | undefined {
  const question = questions.find((candidate) => candidate.id === change.blockId);
  if (question === undefined) return { code: "mutation.target-missing", path: [change.blockId] };
  const { blockId: _, expected, ...field } = change;
  const next = applyBlockField(question, field as BlockField);
  if (sameField(readBlockField(question,change.field),field as BlockField)) return { code: "mutation.no-op" };
  if (expected !== undefined && expected !== null && !sameField(readBlockField(question, change.field), expected)) return { code: "mutation.target-mismatch", path: [change.blockId] };
  const refused = blockFieldRefusal(next, field as BlockField);
  return refused === undefined ? undefined : { code: refused, path: [change.blockId] };
}
