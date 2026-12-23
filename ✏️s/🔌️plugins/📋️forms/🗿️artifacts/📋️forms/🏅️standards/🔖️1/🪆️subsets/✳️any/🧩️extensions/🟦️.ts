import type { LocalizedLabel, ShellLocale, ShellTerminology } from "@semio-tech/framework-manifest";
import type { DslValue, FormQuestion } from "../🧬️schema/🧱️form-model/🟦️.ts";
import{parseFormsValue}from"../🧬️schema/🌱️value/🟦️.ts";
import{FORM_BUILTIN_KINDS}from"../🧬️schema/🧱️form-model/🟦️.ts";

export type ExtensionSurface = { surface: "blueprint" } | { surface: "try"; windowId: string; windowKindId: "forms-try" } | { surface: "try" };

export type ExtensionRenderPayload = ExtensionSurface & {
  exampleId?: string;
  params: DslValue;
  authoredParams: DslValue;
  questionId: string;
  controllerId: string;
  interactive: boolean;
}

/** 🎨️ Carries authored routing and exact answers without choosing a provider fixture. */
export function extensionRenderPayload(question: FormQuestion, values: Readonly<Record<string, DslValue>>, controllerId: string, target: ExtensionSurface, interactive: boolean): ExtensionRenderPayload {
  return {
    ...(question.exampleId !== undefined ? { exampleId: question.exampleId } : {}),
    params: parseFormsValue(Object.hasOwn(values, question.id) ? values[question.id]! : question.params ?? {kind:"object",members:[]}),
    authoredParams: parseFormsValue(question.params ?? {kind:"object",members:[]}),
    questionId: question.id,
    controllerId,
    ...target,
    interactive,
  };
}

export type QuestionKindContribution = {
  appId: string;
  questionKind: string;
  label: LocalizedLabel;
  iconId: string;
  paramsBodyKey: string;
  previewBodyKey: string;
  defaultValueJson?: string;
};

/** 🌐️ Resolves contributed copy using the caller’s explicit language and terminology. */
export function questionKindLabel(contribution: QuestionKindContribution, terminology: ShellTerminology, locale: ShellLocale): string {
  return contribution.label[terminology][locale];
}

export const FORMS_QUESTION_KIND_TOPIC = "forms.questionKind";

export type ContributionEntry = { readonly pluginId: string; readonly topicContribution?: { readonly topic: string; readonly payload: unknown } };
export type RegisteredQuestionKind = { pluginId: string; contribution: QuestionKindContribution };
export type QuestionKindProblem = { code: "invalid" | "reserved" | "duplicate"; pluginId: string; questionKind?: string; winner?: string };
export type QuestionKindRegistry = { kinds: RegisteredQuestionKind[]; problems: QuestionKindProblem[] };

const FIELDS = ["appId", "questionKind", "label", "iconId", "paramsBodyKey", "previewBodyKey", "defaultValueJson"];
const isObject = (value: unknown): value is Record<string, unknown> => !!value && typeof value === "object" && !Array.isArray(value);
const isText = (value: unknown): value is string => typeof value === "string" && value.length > 0;
const hasExactly = (value: unknown, keys: readonly string[]): value is Record<string, unknown> => isObject(value) && Object.keys(value).length === keys.length && keys.every(key => Object.hasOwn(value, key));

function isObjectJson(source: string): boolean {
  try { return isObject(JSON.parse(source)); } catch { return false; }
}

function decodeContribution(payload: unknown): QuestionKindContribution | null {
  if (!isObject(payload) || Object.keys(payload).some(key => !FIELDS.includes(key))) return null;
  if (![payload.appId, payload.questionKind, payload.iconId, payload.paramsBodyKey, payload.previewBodyKey].every(isText)) return null;
  const label = payload.label;
  if (!hasExactly(label, ["native", "reuse"]) || !["native", "reuse"].every(terminology => { const words = label[terminology]; return hasExactly(words, ["en", "de"]) && isText(words.en) && isText(words.de); })) return null;
  if (payload.defaultValueJson !== undefined && !(typeof payload.defaultValueJson === "string" && isObjectJson(payload.defaultValueJson))) return null;
  return payload as QuestionKindContribution;
}

/** 🗂️ Every usable contributed kind and every refused contribution, independent of the order the host pushed them in: the lowest plugin id owns a kind. */
export function questionKindRegistry(entries: readonly ContributionEntry[]): QuestionKindRegistry {
  const kinds: RegisteredQuestionKind[] = [], problems: QuestionKindProblem[] = [], seen = new Set<string>();
  const ordered = entries.filter(entry => entry.topicContribution?.topic === FORMS_QUESTION_KIND_TOPIC).sort((left, right) => left.pluginId < right.pluginId ? -1 : left.pluginId > right.pluginId ? 1 : 0);
  for (const { pluginId, topicContribution } of ordered) {
    const payload = topicContribution!.payload;
    const identity = JSON.stringify([pluginId, payload]);
    if (seen.has(identity)) continue;
    seen.add(identity);
    const contribution = decodeContribution(payload);
    if (!contribution) {
      const questionKind = isObject(payload) && isText(payload.questionKind) ? payload.questionKind : undefined;
      problems.push({ code: "invalid", pluginId, ...(questionKind === undefined ? {} : { questionKind }) });
      continue;
    }
    const { questionKind } = contribution;
    const winner = kinds.find(row => row.contribution.questionKind === questionKind);
    if ((FORM_BUILTIN_KINDS as readonly string[]).includes(questionKind)) problems.push({ code: "reserved", pluginId, questionKind });
    else if (winner) problems.push({ code: "duplicate", pluginId, questionKind, winner: winner.pluginId });
    else kinds.push({ pluginId, contribution });
  }
  return { kinds, problems };
}
