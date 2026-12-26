/** 🔗️ A form that travels in a link: the TypeScript twin of `🦀️.rs`. The link is untrusted input. */
import { answerError } from "../🧬️schema/✅️validation/🟦️.ts";
import { type FormsDefinition } from "../🧬️schema/📝️definition/🟦️.ts";
import type { FormQuestion } from "../🧬️schema/🧱️form-model/🟦️.ts";
import { type FormsResponse } from "../🧬️schema/📨️response/🟦️.ts";
import { defaultFormsJsonReadControl, formsDefinitionJsonText, formsJsonNumber, parseFormsJsonDefinition, parseFormsJsonResponse, parseFormsJsonValue, readFormsJsonText, type FormsJsonReadControl } from "../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";

export const SHARED_TITLE_MAXIMUM_CHARS = 512;
export type SharedForm = Readonly<{ title?: string; definition: FormsDefinition }>;

const local = (source: unknown): boolean => typeof source === "string" && source.startsWith("data:image/");

/** 🙈️ Drops every picture the recipient's browser would have to fetch from elsewhere. */
function withoutRemoteImages<T extends { src?: string }>(entry: T): T {
  if (entry.src === undefined || local(entry.src)) return entry;
  const { src: _, ...rest } = entry;
  return rest as T;
}

function coerced(kind: string, text: string): unknown {
  if (["number", "slider", "rating", "scale"].includes(kind)) return /^-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?$/.test(text.trim()) && Number.isFinite(Number(text)) ? formsJsonNumber(text.trim()) : undefined;
  if (kind === "boolean") return text === "true" ? true : text === "false" ? false : undefined;
  return kind === "multi" || kind === "ranking" ? text.split(",") : text;
}

/** ✍️ Takes a prefill as the question's starting answer when the question accepts it. */
function prefilled(question: FormQuestion, text: string | undefined): FormQuestion {
  const value = text === undefined ? undefined : coerced(question.kind, text);
  if (value === undefined) return question;
  const parsed = parseFormsJsonValue(value);
  if (answerError(question, parsed) !== null) return question;
  return { ...question, default: parsed };
}

/** 📖️ Reads the payload of a link; `null` refuses it. */
export async function openSharedForm(payload: string, parameters: Readonly<Record<string, string>>, control: FormsJsonReadControl = defaultFormsJsonReadControl()): Promise<SharedForm | null> {
  try {
    const value = await readFormsJsonText(payload, control) as Record<string, unknown>;
    if (value === null || typeof value !== "object" || Array.isArray(value) || Object.keys(value).some((key) => key !== "title" && key !== "definition")) return null;
    const { title } = value;
    if (title !== undefined && (typeof title !== "string" || [...title].length > SHARED_TITLE_MAXIMUM_CHARS)) return null;
    const definition = parseFormsJsonDefinition(value.definition);
    const steps = definition.steps.map((step) => ({
      ...step,
      blocks: step.blocks.map((question) => {
        const safe = withoutRemoteImages(question);
        const options = safe.options === undefined ? safe : { ...safe, options: safe.options.map(withoutRemoteImages) };
        return prefilled(options, Object.hasOwn(parameters, question.id) ? parameters[question.id] : undefined);
      }),
    }));
    return { ...(title === undefined ? {} : { title }), definition: { ...definition, steps } };
  } catch {
    return null;
  }
}

/** 📦️ The envelope of a link that opens the form for filling. */
export function sharedFormEnvelope(form: SharedForm): { payload: string; mode: "fill" } {
  return { mode: "fill", payload: `{${form.title === undefined ? "" : `"title":${JSON.stringify(form.title)},`}"definition":${formsDefinitionJsonText(form.definition)}}` };
}

export const ANSWER_FILE_SCHEMA = "forms.answers";

/** 📖️ Reads an answer file a respondent sent; `null` refuses it as a whole. */
export async function readAnswerFile(text: string, control: FormsJsonReadControl = defaultFormsJsonReadControl()): Promise<FormsResponse[] | null> {
  try {
    const value = await readFormsJsonText(text, control) as Record<string, unknown>;
    if (value === null || typeof value !== "object" || value.schema !== ANSWER_FILE_SCHEMA || !Array.isArray(value.responses) || Object.keys(value).length !== 2) return null;
    return value.responses.map(parseFormsJsonResponse);
  } catch {
    return null;
  }
}

const identical = (left: FormsResponse, right: FormsResponse): boolean => {
  const text = (response: FormsResponse) => JSON.stringify([response.submittedAt, response.definitionVersion, response.answers], (_, value) => (typeof value === "bigint" ? `${value}n` : value));
  return text(left) === text(right);
};

/** 🔀️ Adds the submissions the form does not hold; a held identity is never added twice and never overwritten. */
export function mergeAnswers(held: readonly FormsResponse[], incoming: readonly FormsResponse[]): { added: FormsResponse[]; present: string[]; conflicting: string[] } {
  const known = new Map(held.map((response) => [response.id, response]));
  const added: FormsResponse[] = [];
  const present: string[] = [];
  const conflicting: string[] = [];
  for (const response of incoming) {
    const existing = known.get(response.id);
    if (existing === undefined) {
      known.set(response.id, response);
      added.push(response);
    } else (identical(existing, response) ? present : conflicting).push(response.id);
  }
  return { added, present, conflicting };
}
