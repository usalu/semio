import { parseSchemaRecord } from "@semio-tech/framework/schema/record";
import type { DslValue, FormExpr, FormQuestion, FormQuestionRules, FormStep } from "../🧱️form-model/🟦️.ts";
import{compilePattern}from"../✅️validation/🔤️pattern/🟦️.ts";
import{isTemporal}from"../✅️validation/🟦️.ts";
import{parseIntrinsicValue}from"@semio-tech/framework/value/schema";

/** 📝️ Authoritative form content survives standalone document reloads. */
export interface FormsWelcome { title?: string; text?: string; button?: string }
/** 🙏️ The page shown after a submission. */
export interface FormsThanks { title?: string; text?: string }
/** ⚙️ How the form is answered. */
export interface FormsSettings { submitLabel?: string; showProgress?: boolean; review?: boolean; closed?: boolean; responseLimit?: number }
/** 📝️ Authoritative form content survives standalone document reloads. */
export interface FormsDefinition { steps: FormStep[]; description?: string; welcome?: FormsWelcome; thanks?: FormsThanks; settings?: FormsSettings }

/** 🌳️ Admits only the closed condition language. */
export function parseCondition(value: unknown): FormExpr {
  let result:FormExpr|undefined;const active=new Set<object>(),pending:({value:unknown;put:(expr:FormExpr)=>void}|{close:object})[]=[{value,put:expr=>{result=expr}}];
  while(pending.length){const frame=pending.pop()!;if("close"in frame){active.delete(frame.close);continue;}const source=frame.value;if(!source||typeof source!=="object"||Array.isArray(source)||active.has(source)||!("kind"in source))throw Error("invalid-condition");active.add(source);pending.push({close:source});
    const put=frame.put;switch(source.kind){
      case"const":{const row=parseSchemaRecord(source,["kind","value"]);put({kind:"const",value:parseIntrinsicValue(row.value)});break;}
      case"var":{const row=parseSchemaRecord(source,["kind","name"]);if(typeof row.name!=="string")throw Error("invalid-condition");put({kind:"var",name:row.name});break;}
      case"eq":case"greater":case"less":case"contains":{const row=parseSchemaRecord(source,["kind","left","right"]),expr={kind:source.kind}as FormExpr&{kind:"eq"};put(expr);pending.push({value:row.right,put:value=>{expr.right=value}},{value:row.left,put:value=>{expr.left=value}});break;}
      case"and":case"or":{const row=parseSchemaRecord(source,["kind","items"]);if(!Array.isArray(row.items))throw Error("invalid-condition");const items:FormExpr[]=new Array(row.items.length);put({kind:source.kind,items});for(let i=row.items.length-1;i>=0;i--)pending.push({value:row.items[i],put:value=>{items[i]=value}});break;}
      case"truthy":case"not":{const row=parseSchemaRecord(source,["kind","expr"]),expr={kind:source.kind}as FormExpr&{kind:"truthy"};put(expr);pending.push({value:row.expr,put:value=>{expr.expr=value}});break;}
      default:throw Error("invalid-condition");
    }
  }return result!;
}

/** 🪪️ Decodes the schema's complete field contract without external runtime dependencies. */
export function parseFormsDefinition(value: unknown): FormsDefinition {
  const root = parseSchemaRecord(value, ["steps", "description", "welcome", "thanks", "settings"]);
  if (!Array.isArray(root.steps)) throw new Error("invalid form steps");
  const stepIds = new Set<string>(), questionIds = new Set<string>();
  const unique = (value: unknown, seen: Set<string>): string => {
    if (typeof value !== "string" || !value || seen.has(value)) throw new Error("invalid or duplicate identity");
    seen.add(value); return value;
  };
  const steps = root.steps.map(value => {
    const step = {...parseSchemaRecord(value, ["id", "title", "description", "blocks", "condition"])};
    if (step.condition !== undefined) step.condition = parseCondition(step.condition);
    unique(step.id, stepIds);
    if (typeof step.title !== "string" || step.description !== undefined && typeof step.description !== "string" || !Array.isArray(step.blocks)) throw new Error("invalid step");
    const blocks = step.blocks.map(value => {
      const question = {...parseSchemaRecord(value, ["id", "label", "kind", "description", "required", "placeholder", "default", "min", "max", "step", "unit", "text", "options", "fields", "schema", "src", "accept", "exampleId", "params", "condition", "rules", "appearance", "allowOther", "rows", "alt"])};
      unique(question.id, questionIds);
      if (typeof question.kind !== "string" || !question.kind.trim() || typeof question.label !== "string") throw new Error("invalid question");
      if (question.rules !== undefined) question.rules = parseQuestionRules(question.rules);
      if (question.allowOther !== undefined && typeof question.allowOther !== "boolean") throw new Error("invalid other flag");
      for (const key of ["description", "placeholder", "unit", "text", "schema", "src", "accept", "exampleId", "appearance", "alt"]) if (question[key] !== undefined && typeof question[key] !== "string") throw new Error("invalid question text");
      if (question.required !== undefined && typeof question.required !== "boolean") throw new Error("invalid required flag");
      for (const key of ["min", "max", "step"]) if (question[key] !== undefined && (typeof question[key] !== "number" || !Number.isFinite(question[key]))) throw new Error("invalid question range");
      if (typeof question.min === "number" && typeof question.max === "number" && question.min > question.max || typeof question.step === "number" && question.step <= 0) throw new Error("invalid question range");
      for (const [collection, identity, allowed] of [["options", "value", ["value", "label", "src"]], ["rows", "value", ["value", "label", "src"]], ["fields", "key", ["key", "label", "value"]]] as const) {
        if (question[collection] === undefined) continue;
        if (!Array.isArray(question[collection])) throw new Error("invalid question collection");
        const seen = new Set<string>();
        for (const entry of question[collection] as unknown[]) {
          const item = parseSchemaRecord(entry, allowed);
          unique(item[identity], seen);
          if (collection !== "fields" && (typeof item.label !== "string" || item.src !== undefined && typeof item.src !== "string") || collection === "fields" && item.label !== undefined && typeof item.label !== "string") throw new Error("invalid collection label");
          if (collection === "fields" && item.value !== undefined && (typeof item.value !== "number" || !Number.isFinite(item.value))) throw new Error("invalid vector value");
        }
      }
      if(question.default!==undefined)question.default=parseIntrinsicValue(question.default);
      if(question.params!==undefined){question.params=parseIntrinsicValue(question.params);if((question.params as DslValue).kind!=="object")throw Error("invalid extension parameters");}
      if (question.condition !== undefined) question.condition = parseCondition(question.condition);
      return question as unknown as FormQuestion;
    });
    return { ...step, blocks } as unknown as FormStep;
  });
  return {
    steps,
    ...(root.description === undefined ? {} : { description: text(root.description) }),
    ...(root.welcome === undefined ? {} : { welcome: parseWelcome(root.welcome) }),
    ...(root.thanks === undefined ? {} : { thanks: parseThanks(root.thanks) }),
    ...(root.settings === undefined ? {} : { settings: parseSettings(root.settings) }),
  };
}

const text = (value: unknown): string => { if (typeof value !== "string") throw new Error("invalid form text"); return value; };
const flag = (value: unknown): boolean => { if (typeof value !== "boolean") throw new Error("invalid form flag"); return value; };
const count = (value: unknown): number => { if (typeof value !== "number" || !Number.isInteger(value) || value < 0 || value > 4_294_967_295) throw new Error("invalid form count"); return value; };
function members<T>(value: unknown, readers: Record<string, (entry: unknown) => unknown>): T {
  const row = parseSchemaRecord(value, Object.keys(readers));
  return Object.fromEntries(Object.entries(row).filter(([, entry]) => entry !== undefined).map(([key, entry]) => [key, readers[key]!(entry)])) as T;
}

/** 📏️ Admits the closed rule record; a pattern must belong to the owned subset. */
export function parseQuestionRules(value: unknown): FormQuestionRules {
  const rules = members<FormQuestionRules>(value, { minLength: count, maxLength: count, pattern: entry => { if (entry !== "") compilePattern(text(entry)); return text(entry); }, minSelected: count, maxSelected: count, earliest: text, latest: text, message: text });
  const inverted = (low: number | undefined, high: number | undefined) => low !== undefined && high !== undefined && low > high;
  const { earliest, latest } = rules;
  if (inverted(rules.minLength, rules.maxLength) || inverted(rules.minSelected, rules.maxSelected) || earliest !== undefined && latest !== undefined && ["date", "time", "dateTime"].some(kind => isTemporal(kind, earliest) && isTemporal(kind, latest) && earliest > latest)) throw new Error("contradictory question rules");
  return rules;
}
/** 👋️ Admits the page before the first step. */
export function parseWelcome(value: unknown): FormsWelcome { return members(value, { title: text, text, button: text }); }
/** 🙏️ Admits the page after a submission. */
export function parseThanks(value: unknown): FormsThanks { return members(value, { title: text, text }); }
/** ⚙️ Admits the answering settings. */
export function parseSettings(value: unknown): FormsSettings { return members(value, { submitLabel: text, showProgress: flag, review: flag, closed: flag, responseLimit: count }); }
/** 🌱️ A blank form starts with one editable page and no questions. */
export function blankFormsDefinition(): FormsDefinition {
  return { steps: [{ id: "s", title: "Inputs", blocks: [] }] };
}
