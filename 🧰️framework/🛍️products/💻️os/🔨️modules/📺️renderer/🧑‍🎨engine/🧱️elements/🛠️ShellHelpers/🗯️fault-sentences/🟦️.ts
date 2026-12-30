/** 🗯️ What a person reads when a program refuses or fails a step: one sentence per fault code saying what happened and what to
 * do. The code itself goes to the console and the notice's details, never into the sentence. */
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import table from "./🔣️.json" with { type: "json" };
import { serviceRefusalSentenceV1 } from "../../🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🗣️refusal/🟦️.ts";

type SentenceKey = keyof typeof table.sentences;

/** 🏷️ Whether the table names `code`: every code the framework and the raster program declare. Another program's own code is
 * not named and keeps that program's words. */
export function faultNamedV1(code: string): boolean {
  return Object.hasOwn(table.codes, code);
}

/** 📖️ The sentence of `code` in `locale`; a code no table row names reads as a fault inside the program. */
export function faultSentenceV1(code: string, locale: string): string {
  const key = (Object.hasOwn(table.codes, code) ? table.codes[code as keyof typeof table.codes] : "internal") as SentenceKey;
  return localizedLabelTextV1(table.sentences[key], locale);
}

/** 🩺️ A running operation's notice: the sentence of a code the table names, else the program's own words. */
export function diagnosticSentenceV1(diagnostic: Readonly<{ code: string; message: string }>, locale: string): string {
  const service = serviceRefusalSentenceV1(diagnostic.code, locale);
  if (service !== null) return service;
  if (!faultNamedV1(diagnostic.code)) return diagnostic.message;
  console.warn(`${diagnostic.code}: ${diagnostic.message}`);
  return faultSentenceV1(diagnostic.code, locale);
}
