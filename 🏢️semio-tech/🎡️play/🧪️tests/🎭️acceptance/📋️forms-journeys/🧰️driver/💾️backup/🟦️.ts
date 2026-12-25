/** 💾️ The backup documents the journeys import, built from the fixture. */
import journeys from "../../../🧫️fixtures/📋️forms/🗺️journeys/🔣️.json" with { type: "json" };

export type Language = "en" | "de";
export type Text = Record<Language, string>;

/** 🌐️ Replaces every `{ en, de }` text by the requested language. */
export function localize(value: unknown, language: Language): unknown {
  if (Array.isArray(value)) return value.map(item => localize(item, language));
  if (!value || typeof value !== "object") return value;
  const keys = Object.keys(value);
  if (keys.length === 2 && "en" in value && "de" in value) return (value as Text)[language];
  return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, localize(item, language)]));
}

export interface BackupQuestion { id: string; label: string; kind: string; required?: boolean; options?: { value: string; label: string }[] }
export interface Backup {
  schema: "forms.form"; id: string; version: string; title: string;
  definition: { steps: { id: string; title: string; blocks: BackupQuestion[] }[]; settings?: Record<string, unknown> } & Record<string, unknown>;
  responses: { id: string; submittedAt: number; definitionVersion: string; answers: { questionId: string; label: string; kind: string; value: unknown }[] }[];
  structure: unknown; results: unknown;
}

const child = (id: string, name: string, subset: string) => ({ childId: `${id}-${name}`, target: { artifactId: `${id}-${name}`, dialect: { artifactKind: "s.stdio.semio", standard: "v1", subset } } });

/** 💾️ A backup file as `exportSnapshot` writes it and `importForm` reads it. */
export function backup(id: string, title: string, definition: unknown, responses: unknown = []): Backup {
  return { schema: "forms.form", id, version: "1", title, definition, responses, structure: child(id, "structure", "value"), results: child(id, "results", "table") } as Backup;
}

/** 🐾️ The journey form of the fixture in one language. */
export function journeyForm(language: Language, settings: Record<string, unknown> = {}, responses = 0): Backup {
  const form = localize(journeys.form, language) as { id: string; title: string; definition: Backup["definition"] };
  const stored = localize(journeys.responses.slice(0, responses), language);
  return backup(form.id, form.title, { ...form.definition, settings: { ...form.definition.settings, ...settings } }, stored);
}

type Features = typeof journeys.features;
type Definition = Backup["definition"];
const titled = <T>(id: string, title: Features["quiz"]["title"], definition: T, language: Language, responses: unknown = []) => backup(id, title[language], localize(definition, language), responses);

/** 🏆️ The scored quiz of the fixture. */
export const quizForm = (language: Language): Backup => titled("quiz-journey", journeys.features.quiz.title, journeys.features.quiz.definition, language);

/** 🧮️ One page with the numbers a calculated question is authored over. */
export function calculationForm(language: Language): Backup {
  const { title, factors } = journeys.features.calculation;
  return titled("calculation", title, { steps: [{ id: "page", title, blocks: factors }] }, language);
}

/** ✒️ One required signature. */
export function signatureForm(language: Language): Backup {
  const { title, page, question } = journeys.features.signature;
  return titled("signature", title, { steps: [{ id: "sign", title: page, blocks: [{ id: "signature", kind: "signature", label: question, required: true }] }] }, language);
}

/** 🗃️ Every answerable question kind with one stored response. */
export function everyKindForm(language: Language): Backup {
  const entries = journeys.features.everyKind;
  const text = journeys.features.calculation.title;
  const questions = entries.map(entry => entry.question);
  const answers = entries.map(entry => ({ questionId: entry.question.id, label: entry.question.label, kind: entry.question.kind, value: entry.value }));
  return titled("every-kind", text, { steps: [{ id: "all", title: text, blocks: questions }] } as unknown as Definition, language, localize([{ id: "every-1", submittedAt: 1700000000000, definitionVersion: "1", answers }], language));
}
