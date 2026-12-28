/** 🗣️ What a person is told when a command needs a service that only documents of a shared space have. */
import { localizedLabelTextV1 } from "../../../📣️replay-refusal/🟦️.ts";

const UNSERVED = /^(?:installed-service\.unavailable|inference-proposal: (?:exact document owner|authenticated authority) required)$/u;

/** 🔌️ The sentence for a refusal that means "no service here", `null` for every other error. */
export function serviceRefusalTextV1(error: unknown, locale: string): string | null {
  if (!(error instanceof Error) || !UNSERVED.test(error.message)) return null;
  return localizedLabelTextV1({
    en: "This command needs a document in a shared space. Documents that are kept only on this device cannot use it.",
    de: "Dieser Befehl braucht ein Dokument in einem gemeinsamen Bereich. Dokumente, die nur auf diesem Gerät liegen, können ihn nicht nutzen.",
  }, locale);
}
