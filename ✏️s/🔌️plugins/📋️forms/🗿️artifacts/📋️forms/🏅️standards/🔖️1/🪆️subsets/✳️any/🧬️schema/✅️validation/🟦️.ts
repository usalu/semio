/** ✅️ Answer validation shared by preview, navigation and submission; the TypeScript twin of the sibling `🦀️.rs`. */
import { FORM_BUILTIN_KINDS, type DslValue, type FormQuestion, type FormStep } from "../🧱️form-model/🟦️.ts";
import { formsValueNumber } from "../🌱️value/🟦️.ts";
import { visibleQuestions } from "../🧮️condition/🟦️.ts";
import { compilePattern, patternMatches } from "./🔤️pattern/🟦️.ts";

export const FORMS_TEXT_MAX_LENGTH = 100_000;
export const FORMS_FILE_MAX_BYTES = 4_194_304;
export const FORMS_FILE_NAME_MAX_LENGTH = 255;
export const FORMS_MEDIA_TYPE_MAX_LENGTH = 127;
export const FORMS_SIGNATURE_MAX_EXTENT = 4096;
export const FORMS_SIGNATURE_MAX_STROKES = 512;
export const FORMS_SIGNATURE_MAX_POINTS = 20_000;
export const FORMS_RATING_DEFAULT_MAX = 5;
export const FORMS_RATING_MAX = 10;
export const FORMS_SCALE_DEFAULT_MIN = 0;
export const FORMS_SCALE_DEFAULT_MAX = 10;

export type AnswerErrorCode = "required" | "type" | "range" | "step" | "option" | "date" | "color" | "vector" | "format" | "tooShort" | "tooLong" | "pattern" | "tooFew" | "tooMany" | "tooEarly" | "tooLate" | "ranking" | "matrix" | "signature" | "file";
export interface FormsAnswerError { questionId: string; code: AnswerErrorCode; bound?: number | string }
type Refusal = { code: AnswerErrorCode; bound?: number | string } | null;

/** 🌱️ A question starts unanswered unless it declares a default. */
export function initialAnswer(question: FormQuestion): DslValue { return question.default ?? { kind: "null" }; }

const blank = (value: DslValue) => value.kind === "text" && value.value.trim() === "";
const member = (value: DslValue, name: string): DslValue | undefined => value.kind === "object" ? value.members.find(entry => entry.name === name)?.value : undefined;
const otherText = (value: DslValue): DslValue | undefined => value.kind === "object" && value.members.length === 1 && value.members[0]!.name === "other" && value.members[0]!.value.kind === "text" ? value.members[0]!.value : undefined;

/** 🕳️ Whether `value` counts as no answer. */
export function isUnanswered(question: FormQuestion, value: DslValue): boolean {
  if (value.kind === "null" || blank(value) || value.kind === "array" && value.items.length === 0 || value.kind === "object" && value.members.length === 0) return true;
  if (question.kind === "single") { const other = otherText(value); return other !== undefined && blank(other); }
  if (question.kind === "signature") { const strokes = member(value, "strokes"); return strokes?.kind === "array" && strokes.items.length === 0; }
  return false;
}

const integer = (value: DslValue | undefined): number | undefined => { const number = value === undefined ? undefined : formsValueNumber(value); return number !== undefined && Number.isInteger(number) ? number : undefined; };
const scalars = (value: string) => { let count = 0; for (const _ of value) count++; return count; };
const refuse = (code: AnswerErrorCode, bound?: number | string): Refusal => bound === undefined ? { code } : { code, bound };

function validDate(value: string): boolean {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return false;
  const [year, month, day] = value.split("-").map(Number) as [number, number, number];
  const leap = year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
  return month >= 1 && month <= 12 && day >= 1 && day <= [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month - 1]!;
}
const validTime = (value: string) => /^([01]\d|2[0-3]):[0-5]\d$/.test(value);
const validDateTime = (value: string) => value.length === 16 && value[10] === "T" && validDate(value.slice(0, 10)) && validTime(value.slice(11));
/** 🕰️ Whether `value` is the ISO text of a `date`, `time` or `dateTime` question. */
export function isTemporal(kind: string, value: string): boolean { return kind === "date" ? validDate(value) : kind === "time" ? validTime(value) : kind === "dateTime" && validDateTime(value); }

const spaced = /[\u0000-\u0020\u007f-\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000\ufeff]/;
function validEmail(value: string): boolean {
  const parts = value.split("@");
  if (scalars(value) > 254 || spaced.test(value) || parts.length !== 2 || parts[0] === "") return false;
  const labels = parts[1]!.split(".");
  return labels.length >= 2 && labels.every(label => label !== "");
}
function validUrlHost(host: string): boolean {
  let decoded: string;
  try { decoded = decodeURIComponent(host); } catch { return false; }
  return decoded !== "" && !/[\u0000-\u0020\u007f#%/:<>?@[\]\\^|]/u.test(decoded);
}
function validUrl(value: string): boolean {
  const rest = /^[Hh][Tt][Tt][Pp][Ss]?:\/\/([^/?#]*)/.exec(value);
  if (rest === null || spaced.test(value)) return false;
  const authority = rest[1]!.slice(rest[1]!.lastIndexOf("@") + 1);
  if (authority === "" || authority.startsWith(":")) return false;
  let port: string;
  if (authority.startsWith("[")) {
    const end = authority.indexOf("]");
    if (end < 0) return false;
    try { new URL(`http://${authority.slice(0, end + 1)}`); } catch { return false; }
    const suffix = authority.slice(end + 1);
    if (suffix === "") return true;
    if (!suffix.startsWith(":")) return false;
    port = suffix.slice(1);
  } else {
    const colon = authority.lastIndexOf(":");
    if (!validUrlHost(colon < 0 ? authority : authority.slice(0, colon))) return false;
    if (colon < 0) return true;
    port = authority.slice(colon + 1);
  }
  if (!/^\d*$/.test(port)) return false;
  const significant = port.replace(/^0+/, "");
  return significant.length <= 5 && (significant === "" || Number(significant) <= 65535);
}
function validPhone(value: string): boolean {
  if (!/^\+?[0-9 ().\/-]*$/.test(value)) return false;
  const digits = value.replace(/[^0-9]/g, "").length;
  return digits >= 5 && digits <= 15;
}

function textRefusal(question: FormQuestion, value: string): Refusal {
  const rules = question.rules ?? {}, length = scalars(value), maximum = Math.min(rules.maxLength ?? FORMS_TEXT_MAX_LENGTH, FORMS_TEXT_MAX_LENGTH);
  if (rules.minLength !== undefined && length < rules.minLength) return refuse("tooShort", rules.minLength);
  if (length > maximum) return refuse("tooLong", maximum);
  if (rules.pattern !== undefined && rules.pattern !== "") {
    let pattern; try { pattern = compilePattern(rules.pattern); } catch { return null; }
    if (!patternMatches(pattern, value)) return refuse("pattern");
  }
  return null;
}
function finiteNumber(value: DslValue): number | bigint | undefined {
  if (value.kind === "signed" || value.kind === "unsigned") return value.value;
  const number = formsValueNumber(value);
  return number !== undefined && Number.isFinite(number) ? number : undefined;
}

function boundsRefusal(value: number | bigint, minimum: number | undefined, maximum: number | undefined): Refusal {
  if (minimum !== undefined && value < minimum) return refuse("range", minimum);
  if (maximum !== undefined && value > maximum) return refuse("range", maximum);
  return null;
}
function stepRefusal(question: FormQuestion, value: number | bigint): Refusal {
  const { step, min = 0 } = question;
  if (step === undefined) return null;
  const integerLimit = 2 ** 127;
  if (typeof value === "bigint" && Number.isInteger(step) && step > 0 && step < integerLimit && Number.isInteger(min) && min >= -integerLimit && min < integerLimit) {
    return (value - BigInt(min)) % BigInt(step) === 0n ? null : refuse("step", step);
  }
  const ticks = (Number(value) - min) / step;
  return !Number.isFinite(ticks) || Math.abs(ticks - Math.round(ticks)) > 1e-9 ? refuse("step", step) : null;
}
/** ⭐️ The highest rating a `rating` question offers. */
export function ratingMaximum(question: FormQuestion): number { return Math.min(Math.max(Math.trunc(question.max ?? FORMS_RATING_DEFAULT_MAX), 1), FORMS_RATING_MAX); }

/** 📎️ Whether a file passes the comma separated `accept` list of extensions, media types and `type/*` wildcards. */
export function acceptsFile(accept: string | undefined, name: string, mediaType: string): boolean {
  const tokens = (accept ?? "").split(",").map(token => token.trim().toLowerCase()).filter(token => token !== "");
  const file = name.toLowerCase(), type = mediaType.toLowerCase();
  return tokens.length === 0 || tokens.some(token => token.startsWith(".") ? file.endsWith(token) : token.endsWith("/*") ? type.startsWith(token.slice(0, -1)) : type === token);
}
function byteLength(value: DslValue | undefined): number | undefined {
  if (value?.kind === "bytes") return value.value.length;
  return value?.kind === "array" && value.items.every(item => { const byte = integer(item); return byte !== undefined && byte >= 0 && byte <= 255; }) ? value.items.length : undefined;
}
function fileRefusal(question: FormQuestion, value: DslValue): Refusal {
  const name = member(value, "name"), mediaType = member(value, "mediaType"), size = integer(member(value, "size")), content = byteLength(member(value, "content"));
  if (value.kind !== "object" || value.members.length !== 4 || name?.kind !== "text" || mediaType?.kind !== "text" || content === undefined || size === undefined) return refuse("type");
  if (content > FORMS_FILE_MAX_BYTES) return refuse("file", FORMS_FILE_MAX_BYTES);
  return size !== content || blank(name) || scalars(name.value) > FORMS_FILE_NAME_MAX_LENGTH || scalars(mediaType.value) > FORMS_MEDIA_TYPE_MAX_LENGTH || !acceptsFile(question.accept, name.value, mediaType.value) ? refuse("file") : null;
}
function signatureRefusal(value: DslValue): Refusal {
  const width = integer(member(value, "width")), height = integer(member(value, "height")), strokes = member(value, "strokes");
  const extent = (side: number | undefined): side is number => side !== undefined && side >= 1 && side <= FORMS_SIGNATURE_MAX_EXTENT;
  if (value.kind !== "object" || value.members.length !== 3 || !extent(width) || !extent(height) || strokes?.kind !== "array" || strokes.items.length > FORMS_SIGNATURE_MAX_STROKES) return refuse("signature");
  let points = 0;
  for (const stroke of strokes.items) {
    if (stroke.kind !== "array" || stroke.items.length === 0 || stroke.items.length % 2 !== 0 || (points += stroke.items.length / 2) > FORMS_SIGNATURE_MAX_POINTS) return refuse("signature");
    for (let index = 0; index < stroke.items.length; index++) {
      const coordinate = integer(stroke.items[index]);
      if (coordinate === undefined || coordinate < 0 || coordinate > (index % 2 === 0 ? width : height)) return refuse("signature");
    }
  }
  return null;
}

function refusal(question: FormQuestion, value: DslValue): Refusal {
  if (question.kind === "note" || question.kind === "image") return null;
  if (isUnanswered(question, value)) return question.required ? refuse("required") : null;
  const options = new Set(question.options?.map(option => option.value));
  switch (question.kind) {
    case "text": case "longText": return value.kind === "text" ? textRefusal(question, value.value) : refuse("type");
    case "email": case "url": case "phone": {
      if (value.kind !== "text") return refuse("type");
      const valid = question.kind === "email" ? validEmail(value.value) : question.kind === "url" ? validUrl(value.value) : validPhone(value.value);
      return valid ? textRefusal(question, value.value) : refuse("format");
    }
    case "boolean": return value.kind === "boolean" ? null : refuse("type");
    case "number": case "slider": {
      const number = finiteNumber(value);
      if (number === undefined) return refuse("type");
      return boundsRefusal(number, question.min, question.max) ?? stepRefusal(question, number);
    }
    case "rating": case "scale": {
      const number = integer(value);
      if (number === undefined) return refuse("type");
      return question.kind === "rating" ? boundsRefusal(number, 1, ratingMaximum(question)) : boundsRefusal(number, question.min ?? FORMS_SCALE_DEFAULT_MIN, question.max ?? FORMS_SCALE_DEFAULT_MAX);
    }
    case "single": {
      if (value.kind === "text") return options.has(value.value) ? null : refuse("option");
      const other = question.allowOther ? otherText(value) : undefined;
      if (other?.kind !== "text") return refuse(value.kind === "object" ? "option" : "type");
      return scalars(other.value) > FORMS_TEXT_MAX_LENGTH ? refuse("tooLong", FORMS_TEXT_MAX_LENGTH) : null;
    }
    case "multi": {
      if (value.kind !== "array") return refuse("type");
      const seen = new Set<string>();
      let others = 0;
      for (const item of value.items) {
        if (item.kind === "text") {
          if (seen.has(item.value) || !options.has(item.value)) return refuse("option");
          seen.add(item.value);
        } else {
          const other = question.allowOther ? otherText(item) : undefined;
          if (other?.kind !== "text" || blank(other) || ++others > 1) return refuse("option");
          if (scalars(other.value) > FORMS_TEXT_MAX_LENGTH) return refuse("tooLong", FORMS_TEXT_MAX_LENGTH);
        }
      }
      const { minSelected, maxSelected } = question.rules ?? {};
      if (minSelected !== undefined && value.items.length < minSelected) return refuse("tooFew", minSelected);
      return maxSelected !== undefined && value.items.length > maxSelected ? refuse("tooMany", maxSelected) : null;
    }
    case "ranking": {
      if (value.kind !== "array") return refuse("type");
      const ranked = new Set(value.items.map(item => item.kind === "text" && options.has(item.value) ? item.value : undefined));
      return ranked.has(undefined) || ranked.size !== value.items.length || ranked.size !== options.size ? refuse("ranking") : null;
    }
    case "matrix": {
      if (value.kind !== "object") return refuse("type");
      const rows = new Set(question.rows?.map(row => row.value)), answered = new Set<string>();
      for (const entry of value.members) {
        if (!rows.has(entry.name) || answered.has(entry.name) || entry.value.kind !== "text" || !options.has(entry.value.value)) return refuse("matrix");
        answered.add(entry.name);
      }
      return question.required && answered.size < rows.size ? refuse("required") : null;
    }
    case "date": case "time": case "dateTime": {
      if (value.kind !== "text") return refuse("type");
      if (!isTemporal(question.kind, value.value)) return refuse(question.kind === "time" ? "format" : "date");
      const { earliest, latest } = question.rules ?? {};
      if (earliest !== undefined && isTemporal(question.kind, earliest) && value.value < earliest) return refuse("tooEarly", earliest);
      return latest !== undefined && isTemporal(question.kind, latest) && value.value > latest ? refuse("tooLate", latest) : null;
    }
    case "color": return value.kind !== "text" ? refuse("type") : /^#[0-9a-fA-F]{6}$/.test(value.value) ? null : refuse("color");
    case "vector": {
      if (value.kind !== "array" || value.items.length !== (question.fields?.length ?? 0)) return refuse("vector");
      const numbers = value.items.map(finiteNumber);
      if (!numbers.every(number => number !== undefined)) return refuse("vector");
      for (const number of numbers) { const out = boundsRefusal(number, question.min, question.max); if (out) return out; }
      for (const number of numbers) { const out = stepRefusal(question, number); if (out) return out; }
      return null;
    }
    case "signature": return signatureRefusal(value);
    case "file": return fileRefusal(question, value);
    default: return value.kind === "object" ? null : refuse("type");
  }
}

/** ❓️ The first refusal of `value` as the answer to `question`. */
export function answerError(question: FormQuestion, value: DslValue): FormsAnswerError | null {
  if (question.kind === "calculated") return null;
  const found = refusal(question, value);
  return found === null ? null : { questionId: question.id, ...found };
}
/** 🧩️ Whether a host that offers the extension kinds `offered` can ask a question of `kind`; every built-in kind can be asked. */
export function isAskable(kind: string, offered: readonly string[]): boolean {
  return (FORM_BUILTIN_KINDS as readonly string[]).includes(kind) || offered.includes(kind);
}
/** 📄️ The refusals of the shown questions of one page; `values` are the effective answers. A question the host cannot ask (an
 * extension kind outside `offered`, when given) never refuses anything. */
export function stepErrors(step: FormStep, values: Readonly<Record<string, DslValue>>, offered?: readonly string[]): FormsAnswerError[] {
  return visibleQuestions(step, values).filter(question => !offered || isAskable(question.kind, offered)).flatMap(question => answerError(question, Object.hasOwn(values, question.id) ? values[question.id]! : { kind: "null" }) ?? []);
}
/** ➡️ Whether the page may be left forwards. */
export function canAdvance(step: FormStep, values: Readonly<Record<string, DslValue>>, offered?: readonly string[]): boolean { return stepErrors(step, values, offered).length === 0; }
