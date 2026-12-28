/** 🗣️ What a person is told when a command needs a service that only documents of a shared space have. */
import { localizedLabelTextV1 } from "../../../📣️replay-refusal/🟦️.ts";

const UNSERVED = /^inference-proposal: (?:exact document owner|authenticated authority) required$/u;

/** 🔌️ Describe a known availability failure identically in immediate and delayed notices. */
export function serviceRefusalSentenceV1(code: string, locale: string): string | null {
  if (code === "installed-service.unavailable") return localizedLabelTextV1({
    en: "This service is unavailable.",
    de: "Dieser Dienst ist nicht verfügbar.",
  }, locale);
  if (code === "inference.capacity") return localizedLabelTextV1({
    en: "Another request is running. Try again when it finishes.",
    de: "Eine andere Anfrage läuft. Versuche es danach erneut.",
  }, locale);
  if (!UNSERVED.test(code)) return null;
  return localizedLabelTextV1({
    en: "This command needs a document in a shared space. Documents that are kept only on this device cannot use it.",
    de: "Dieser Befehl braucht ein Dokument in einem gemeinsamen Bereich. Dokumente, die nur auf diesem Gerät liegen, können ihn nicht nutzen.",
  }, locale);
}

/** 📨️ Leave unexpected exceptions to the command's error handler. */
export function serviceRefusalTextV1(error: unknown, locale: string): string | null {
  return error instanceof Error ? serviceRefusalSentenceV1(error.message, locale) : null;
}
