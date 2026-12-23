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
