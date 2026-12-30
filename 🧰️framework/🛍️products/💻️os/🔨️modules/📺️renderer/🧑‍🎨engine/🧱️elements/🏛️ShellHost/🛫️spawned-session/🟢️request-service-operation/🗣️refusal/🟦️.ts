/** 🗣️ Localized service availability, capacity and ownership messages. */
import { localizedLabelTextV1 } from "../../../📣️replay-refusal/🟦️.ts";
import messages from "./🔣️.json" with { type: "json" };

const codes = new Map(Object.entries(messages.codes));

/** 🔌️ Localizes actionable service refusal codes and leaves unknown codes to the caller. */
export function serviceRefusalSentenceV1(message: string, locale: string): string | null {
  const key = codes.get(message) as keyof typeof messages.labels | undefined;
  return key ? localizedLabelTextV1(messages.labels[key], locale) : null;
}

/** 🗣️ Localizes actionable errors and leaves non-Error values to the caller. */
export function serviceRefusalTextV1(error: unknown, locale: string): string | null {
  return error instanceof Error ? serviceRefusalSentenceV1(error.message, locale) : null;
}
