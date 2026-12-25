/** 🧩️ The bundled form templates, each written once with English and German texts; the TypeScript twin of the sibling `🦀️.rs`. */
import contact from "./📇️contact/🔣️.json";
import eventRegistration from "./🎟️event-registration/🔣️.json";
import customerFeedback from "./⭐️customer-feedback/🔣️.json";
import jobApplication from "./💼️job-application/🔣️.json";
import quiz from "./❓️quiz/🔣️.json";
import consent from "./✍️consent/🔣️.json";
import customBox from "./📦️custom-box/🔣️.json";
import workshop from "./🎓️workshop/🔣️.json";

export type TemplateLanguage = "en" | "de";
export interface FormsTemplate { id: string; title: string; definition: Record<string, unknown> & { steps: { id: string; title: string; condition?: unknown; blocks: { id: string; label: string; kind: string }[] }[] } }

export const TEMPLATE_SOURCES = [contact, eventRegistration, customerFeedback, jobApplication, quiz, consent, customBox, workshop] as const;
export const TEMPLATE_IDS = TEMPLATE_SOURCES.map(source => source.id);

/** 🌐️ Replaces every `{ en, de }` text by the requested language. */
export function localizeTemplate(value: unknown, language: TemplateLanguage): unknown {
  if (Array.isArray(value)) return value.map(item => localizeTemplate(item, language));
  if (!value || typeof value !== "object") return value;
  const entries = Object.entries(value);
  if (entries.length === 2 && "en" in value && "de" in value) return (value as Record<TemplateLanguage, string>)[language];
  return Object.fromEntries(entries.map(([key, item]) => [key, localizeTemplate(item, language)]));
}

/** 🧩️ One template in one language. */
export function formsTemplate(id: string, language: TemplateLanguage): FormsTemplate {
  const source = TEMPLATE_SOURCES.find(item => item.id === id);
  if (!source) throw new Error("forms.template.unknown");
  return localizeTemplate(source, language) as FormsTemplate;
}
