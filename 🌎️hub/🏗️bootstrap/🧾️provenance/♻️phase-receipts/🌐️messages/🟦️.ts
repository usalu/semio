/** 🌐️ Bilingual operator messages of resumable release phases; no language is assumed, callers name one or print both. */
export type PhaseLanguageV1 = "en" | "de";
const TABLE = {
  "lease-held": { en: (a: string) => `phase store is held by process ${a}`, de: (a: string) => `Der Phasenspeicher wird von Prozess ${a} gehalten` },
  "run-summary": { en: (a: string) => `release phases: ${a}`, de: (a: string) => `Release-Phasen: ${a}` },
  "reused": { en: (a: string) => `reused ${a}`, de: (a: string) => `wiederverwendet ${a}` },
  "rebuilt": { en: (a: string) => `rebuilt ${a}`, de: (a: string) => `neu gebaut ${a}` },
  "rejected": { en: (a: string) => `rejected ${a}`, de: (a: string) => `verworfen ${a}` },
  "none": { en: () => "none", de: () => "keine" },
} as const;
export type PhaseMessageCodeV1 = keyof typeof TABLE;

/** 💬️ Renders one message in one language. */
export function phaseMessageV1(language: PhaseLanguageV1, code: PhaseMessageCodeV1, argument = ""): string {
  return TABLE[code][language](argument);
}

/** 💬️ Renders one message in every language, English first and German second, for logs read by any operator. */
export function phaseMessageBothV1(code: PhaseMessageCodeV1, argument = ""): string {
  return `${phaseMessageV1("en", code, argument)} / ${phaseMessageV1("de", code, argument)}`;
}

/** 🧾️ Summarises one resumable run in the given language, naming the reused, rebuilt and rejected phases. */
export function phaseRunSummaryV1(language: PhaseLanguageV1, run: Readonly<{ reused: readonly string[]; rebuilt: readonly string[]; rejected: readonly Readonly<{ phase: string; reason: string }>[] }>): string {
  const list = (names: readonly string[]) => names.length ? names.join(",") : phaseMessageV1(language, "none");
  return phaseMessageV1(language, "run-summary", [`${phaseMessageV1(language, "reused", list(run.reused))}`, `${phaseMessageV1(language, "rebuilt", list(run.rebuilt))}`, `${phaseMessageV1(language, "rejected", list(run.rejected.map(row => `${row.phase}(${row.reason})`)))}`].join("; "));
}
