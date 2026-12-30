import { parseSchemaRecord } from "@semio-tech/framework/schema/record";
import { FORM_BUILTIN_KINDS, type DslValue, type FormExpr, type FormQuestion, type FormQuestionRules, type FormQuestionScore, type FormStep } from "../🧱️form-model/🟦️.ts";
import{formsIntrinsicNumber}from"../🌱️value/🟦️.ts";
import{compilePattern}from"../✅️validation/🔤️pattern/🟦️.ts";
import{isTemporal}from"../✅️validation/🟦️.ts";
import{isExternalLinkV1}from"../../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🖥️host/🔗️external-link/🟦️.ts";
import{parseIntrinsicValue}from"@semio-tech/framework/value/schema";

/** 📝️ Authoritative form content survives standalone document reloads. */
export interface FormsWelcome { title?: string; text?: string; button?: string }
/** 🙏️ The page shown after a submission. */
export interface FormsThanks { title?: string; text?: string; linkLabel?: string; linkUrl?: string }
/** ⚙️ How the form is answered. */
export interface FormsSettings { submitLabel?: string; showProgress?: boolean; review?: boolean; closed?: boolean; responseLimit?: number; showAnswers?: boolean; opensAt?: string; closesAt?: string; shuffleQuestions?: boolean; shuffleOptions?: boolean }
/** 📝️ Authoritative form content survives standalone document reloads. */
export interface FormsDefinition { steps: FormStep[]; description?: string; welcome?: FormsWelcome; thanks?: FormsThanks; settings?: FormsSettings; results?: FormsResultRange[]; theme?: FormsTheme }
/** 🖼️ A raster picture carried inside the form as a data URL, with what it shows. */
export interface FormsPicture { src: string; alt: string }
/** 🎨️ How the form looks to respondents; absent fields keep the app's own look. */
export interface FormsTheme { accent?: string; scheme?: "light" | "dark" | "auto"; font?: "sans" | "serif" | "mono"; corners?: "square" | "rounded" | "round"; cover?: FormsPicture; logo?: FormsPicture }
/** 📏️ The longest data URL a theme picture may be. */
export const FORMS_PICTURE_MAXIMUM_BYTES = 16_384;
/** 🏆️ The text shown when a quiz total lies within `min..=max`. */
export interface FormsResultRange { min: number; max: number; text: string }
/** 💯️ Most points one question may be worth. */
export const FORMS_MAX_POINTS = 1000;

/** 🌳️ Admits only the closed condition language. */
export function parseCondition(value: unknown): FormExpr {
  let result:FormExpr|undefined;const active=new Set<object>(),pending:({value:unknown;put:(expr:FormExpr)=>void}|{close:object})[]=[{value,put:expr=>{result=expr}}];
  while(pending.length){const frame=pending.pop()!;if("close"in frame){active.delete(frame.close);continue;}const source=frame.value;if(!source||typeof source!=="object"||Array.isArray(source)||active.has(source)||!("kind"in source))throw Error("invalid-condition");active.add(source);pending.push({close:source});
    const put=frame.put;switch(source.kind){
      case"const":{const row=parseSchemaRecord(source,["kind","value"]);put({kind:"const",value:parseIntrinsicValue(row.value)});break;}
      case"var":{const row=parseSchemaRecord(source,["kind","name"]);if(typeof row.name!=="string")throw Error("invalid-condition");put({kind:"var",name:row.name});break;}
      case"eq":case"greater":case"less":case"contains":case"add":case"subtract":case"multiply":case"divide":{const row=parseSchemaRecord(source,["kind","left","right"]),expr={kind:source.kind}as FormExpr&{kind:"eq"};put(expr);pending.push({value:row.right,put:value=>{expr.right=value}},{value:row.left,put:value=>{expr.left=value}});break;}
      case"and":case"or":case"concat":{const row=parseSchemaRecord(source,["kind","items"]);if(!Array.isArray(row.items))throw Error("invalid-condition");const items:FormExpr[]=new Array(row.items.length);put({kind:source.kind,items});for(let i=row.items.length-1;i>=0;i--)pending.push({value:row.items[i],put:value=>{items[i]=value}});break;}
      case"truthy":case"not":{const row=parseSchemaRecord(source,["kind","expr"]),expr={kind:source.kind}as FormExpr&{kind:"truthy"};put(expr);pending.push({value:row.expr,put:value=>{expr.expr=value}});break;}
      default:throw Error("invalid-condition");
    }
  }return result!;
}

/** 🪪️ Decodes the schema's complete field contract without external runtime dependencies. */
export function parseFormsDefinition(value: unknown): FormsDefinition {
  const root = parseSchemaRecord(value, ["steps", "description", "welcome", "thanks", "settings", "results", "theme"]);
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
      const question = {...parseSchemaRecord(value, ["id", "label", "kind", "description", "required", "placeholder", "default", "min", "max", "step", "unit", "text", "options", "fields", "schema", "src", "accept", "exampleId", "params", "condition", "rules", "appearance", "allowOther", "rows", "alt", "expression", "score"])};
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
      if (question.expression !== undefined) question.expression = parseCondition(question.expression);
      if (question.score !== undefined) question.score = parseQuestionScore(question.score);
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
    ...(root.results === undefined ? {} : { results: parseResults(root.results) }),
    ...(root.theme === undefined ? {} : { theme: parseTheme(root.theme) }),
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
/** 💯️ Admits the points and correct answer of one question. */
export function parseQuestionScore(value: unknown): FormQuestionScore {
  const row = parseSchemaRecord(value, ["points", "correct"]), points = count(row.points);
  if (points === 0 || points > FORMS_MAX_POINTS) throw new Error("invalid question points");
  return { points, correct: parseIntrinsicValue(row.correct) };
}
/** 🏆️ Admits the result texts by score range. */
export function parseResults(value: unknown): FormsResultRange[] {
  if (!Array.isArray(value)) throw new Error("invalid result ranges");
  return value.map(entry => {
    const row = parseSchemaRecord(entry, ["min", "max", "text"]), range = { min: count(row.min), max: count(row.max), text: text(row.text) };
    if (range.min > range.max) throw new Error("invalid result range");
    return range;
  });
}
/** 📖️ Result ranges as authored text, one `min-max: text` (or `points: text`) per line; `undefined` when a line is neither. */
export function parseResultRanges(source: string): FormsResultRange[] | undefined {
  const ranges: FormsResultRange[] = [];
  for (const line of source.split("\n").filter(line => line.trim())) {
    const match = /^\s*(\d+)\s*(?:-\s*(\d+)\s*)?:(.*)$/.exec(line.replace(/\r$/, ""));
    const min = Number(match?.[1]), max = Number(match?.[2] ?? match?.[1]), text = match?.[3]!.trim();
    if (!match || !text || min > max || max > 4_294_967_295) return undefined;
    ranges.push({ min, max, text });
  }
  return ranges;
}
/** ✍️ The authored text of `ranges`, read back by `parseResultRanges`. */
export function resultRangesText(ranges: readonly FormsResultRange[]): string {
  return ranges.map(range => `${range.min === range.max ? range.min : `${range.min}-${range.max}`}: ${range.text}`).join("\n");
}
/** 💯️ Whether an answer of `kind` can be right or wrong. */
export function isScorable(kind: string): boolean {
  return !["note", "image", "file", "signature"].includes(kind) && (FORM_BUILTIN_KINDS as readonly string[]).includes(kind);
}
/** 🎯️ The correct answer an author typed, in the shape answers of the question have; empty text means none yet. */
export function parseCorrect(question: Pick<FormQuestion, "kind" | "options" | "rows">, source: string): DslValue | undefined {
  const typed = source.trim();
  if (!typed) return { kind: "null" };
  const choice = (choices: FormQuestion["options"], name: string) => (choices?.find(option => option.value === name) ?? choices?.find(option => option.label === name))?.value;
  const number = (value: string) => value.trim() && Number.isFinite(Number(value)) ? Number(value) : undefined;
  const listed = () => typed.split(";").filter(part => part.trim());
  const all = <T>(items: (T | undefined)[]) => items.includes(undefined) ? undefined : items as T[];
  const value = ((): unknown => {
    switch (question.kind) {
      case "number": case "slider": case "rating": case "scale": return number(typed);
      case "calculated": return number(typed) ?? typed;
      case "boolean": return ["true", "yes", "ja"].includes(typed.toLowerCase()) ? true : ["false", "no", "nein"].includes(typed.toLowerCase()) ? false : undefined;
      case "single": return choice(question.options, typed);
      case "multi": case "ranking": return all(listed().map(part => choice(question.options, part.trim())));
      case "vector": return all(listed().map(number));
      case "matrix": {
        const pairs = all(listed().map(part => {
          const at = part.indexOf("="), row = at < 0 ? undefined : choice(question.rows, part.slice(0, at).trim()), chosen = choice(question.options, part.slice(at + 1).trim());
          return row === undefined || chosen === undefined ? undefined : [row, chosen] as const;
        }));
        return pairs && Object.fromEntries(pairs);
      }
      default: return typed;
    }
  })();
  return value === undefined ? undefined : intrinsic(value);
}
function intrinsic(value: unknown): DslValue {
  if (typeof value === "number") return formsIntrinsicNumber(value);
  if (typeof value === "boolean") return { kind: "boolean", value };
  if (typeof value === "string") return { kind: "text", value };
  if (Array.isArray(value)) return { kind: "array", items: value.map(intrinsic) };
  return { kind: "object", members: Object.entries(value as Record<string, unknown>).map(([name, member]) => ({ name, value: intrinsic(member) })) };
}
/** 👋️ Admits the page before the first step. */
export function parseWelcome(value: unknown): FormsWelcome { return members(value, { title: text, text, button: text }); }
/** 🙏️ Admits the page after a submission. */
export function parseThanks(value: unknown): FormsThanks {
  const link = (entry: unknown): string => { if (!isThanksLink(text(entry))) throw new Error("invalid thank-you link"); return entry as string; };
  return members(value, { title: text, text, linkLabel: text, linkUrl: link });
}
/** 🔒️ Whether a thank-you link leads to an `https` address. */
export function isThanksLink(address: string): boolean { return address.startsWith("https://") && isExternalLinkV1(address); }
/** 🕛️ The instant `YYYY-MM-DDTHH:MM` names, in epoch milliseconds; a schedule is read as UTC, so every respondent shares it. */
export function scheduleInstant(value: string): number | undefined { return isTemporal("dateTime", value) ? Date.parse(`${value}:00Z`) : undefined; }
/** 📅️ Whether the form takes answers at one instant. */
export type FormsSchedule = "open" | "upcoming" | "ended";
/** ⏳️ The form opens at `opensAt` and takes no more answers from `closesAt` on. */
export function schedule(settings: FormsSettings | undefined, nowMillis: number): FormsSchedule {
  const instant = (value: string | undefined) => (value === undefined ? undefined : scheduleInstant(value));
  const opens = instant(settings?.opensAt), closes = instant(settings?.closesAt);
  if (opens !== undefined && nowMillis < opens) return "upcoming";
  return closes !== undefined && nowMillis >= closes ? "ended" : "open";
}
/** ⚙️ Admits the answering settings. */
export function parseSettings(value: unknown): FormsSettings {
  const time = (entry: unknown): string => { if (scheduleInstant(text(entry)) === undefined) throw new Error("invalid schedule time"); return entry as string; };
  const settings = members<FormsSettings>(value, { submitLabel: text, showProgress: flag, review: flag, closed: flag, responseLimit: count, showAnswers: flag, opensAt: time, closesAt: time, shuffleQuestions: flag, shuffleOptions: flag });
  if (settings.opensAt !== undefined && settings.closesAt !== undefined && scheduleInstant(settings.opensAt)! >= scheduleInstant(settings.closesAt)!) throw new Error("the form would close before it opens");
  return settings;
}
const choice = <T extends string>(...allowed: T[]) => (value: unknown): T => { if (!allowed.includes(value as T)) throw new Error("unknown theme choice"); return value as T; };
/** 🖼️ Admits only a bounded inline raster picture, so a form never makes a browser fetch from elsewhere. */
export function parsePicture(value: unknown): FormsPicture {
  const picture = members<FormsPicture>(value, { src: text, alt: text });
  if (picture.src === undefined || picture.alt === undefined || picture.src.length > FORMS_PICTURE_MAXIMUM_BYTES || [...picture.alt].length > 256 || !/^data:image\/(png|jpeg|webp|gif);base64,[A-Za-z0-9+/=]*$/.test(picture.src)) throw new Error("invalid theme picture");
  return picture;
}
/** 🎨️ Admits the closed theme record. */
export function parseTheme(value: unknown): FormsTheme {
  const accent = (entry: unknown): string => { if (!/^#[0-9a-fA-F]{6}$/.test(text(entry))) throw new Error("invalid accent colour"); return entry as string; };
  return members(value, { accent, scheme: choice("light", "dark", "auto"), font: choice("sans", "serif", "mono"), corners: choice("square", "rounded", "round"), cover: parsePicture, logo: parsePicture });
}
/** 🌱️ A blank form starts with one editable page and no questions. */
export function blankFormsDefinition(): FormsDefinition {
  return { steps: [{ id: "s", title: "Inputs", blocks: [] }] };
}
