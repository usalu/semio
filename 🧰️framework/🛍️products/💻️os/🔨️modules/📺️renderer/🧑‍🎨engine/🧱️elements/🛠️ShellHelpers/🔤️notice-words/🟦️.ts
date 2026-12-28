/** 🔤️ The one conversion of anything that reaches a toast, banner or announcement into words: a string, an error, a fault,
 * an `{en, de}` label or a manifest label by terminology. Nothing it answers reads `[object Object]`.
 * @see ./🔣️.json */
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import contract from "./🔣️.json" with { type: "json" };

const UNSERIALIZED = /\[object \w+\]/u;

const wordsOf = (value: unknown, terminology: string, language: "en" | "de", depth: number): string => {
  if (typeof value === "string") return UNSERIALIZED.test(value) ? "" : value;
  if (typeof value === "number" || typeof value === "bigint") return String(value);
  if (value === null || typeof value !== "object" || depth > 4) return "";
  if (Array.isArray(value)) return value.map((entry) => wordsOf(entry, terminology, language, depth + 1)).filter(Boolean).join(" ");
  const held = value as Readonly<Record<string, unknown>>;
  for (const key of [language, terminology, "native", "message", "reason", "fault", "cause", "code"]) {
    const words = wordsOf(held[key], terminology, language, depth + 1);
    if (words) return words;
  }
  return "";
};

/** 🗣️ The words of `value` in the person's language. */
export function noticeWordsV1(value: unknown, locale: string, terminology = "native"): string {
  const written = (language: "en" | "de") => wordsOf(value, terminology, language, 0) || contract.unworded[language];
  return localizedLabelTextV1({ en: written("en"), de: written("de") }, locale);
}
