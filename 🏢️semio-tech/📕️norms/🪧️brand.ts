/** 📕️ The landing introduction of semio Norms. */
import type { IntroductionDefinition, ShellLocale } from "@semio-tech/framework";
import { NORMS_NOTICE } from "./🔨️modules/📰️notice/🟦️.ts";

const TEXTS = {
  en: {
    title: "Welcome to semio Norms",
    steps: [
      ["welcome", "Welcome to semio Norms", "Building norms as live checks: DIN, Eurocode, ISO and VDI. Choose a norm, look at its example, change values and see the checks and the 3D view. Everything runs in your browser."],
      ["download", "First opening takes a while", "Each norm family downloads a large module once. A progress bar shows how far it is. A desktop computer is recommended."],
      ["notice", "Check every result", NORMS_NOTICE.en],
    ],
  },
  de: {
    title: "Willkommen bei semio Normen",
    steps: [
      ["welcome", "Willkommen bei semio Normen", "Baunormen als lebendige Prüfungen: DIN, Eurocode, ISO und VDI. Wählen Sie eine Norm, sehen Sie das Beispiel, ändern Sie Werte und sehen Sie Nachweise und 3D-Ansicht. Alles läuft in Ihrem Browser."],
      ["download", "Das erste Öffnen dauert", "Jede Normfamilie lädt einmal ein großes Modul herunter. Ein Fortschrittsbalken zeigt den Stand. Ein Desktop-Computer wird empfohlen."],
      ["notice", "Prüfen Sie jedes Ergebnis", NORMS_NOTICE.de],
    ],
  },
} as const;

/** 🎓️ The introduction in the explicitly supplied locale. */
export function normsIntroduction(locale: ShellLocale): IntroductionDefinition {
  const texts = TEXTS[locale];
  return { title: texts.title, steps: texts.steps.map(([id, title, body]) => ({ id, title, body, introduce: null, show: [], placement: "center", interactions: [], ordered: false, logos: [], demonstrations: [] })) };
}

/** 🧠️ One pristine norm stays mounted at a time, because every norm core holds about 1 GB (edited ones are kept), and nothing boots unasked. */
export const NORMS_LIFECYCLE = { budget: 1, warmOnOverview: false, warmStartMs: 0, warmIntervalMs: 0, suspendIdleMs: 2 * 60_000 } as const;

/** 🔢️ How many norms the landing offers, in the explicitly supplied locale. */
export function normsAppCount(locale: ShellLocale, count: number): string {
  return `${count} ${{ en: count === 1 ? "norm" : "norms", de: count === 1 ? "Norm" : "Normen" }[locale]}`;
}

const GERMAN_TAGLINES: Readonly<Record<string, string>> = {
  din4108: "Wärmeschutz", din16798: "Innenraumklima", din18599: "Energieeffizienz",
  en1990: "Grundlagen der Tragwerksplanung", en1991: "Einwirkungen auf Tragwerke", en1992: "Betontragwerke",
  en1993: "Stahltragwerke", en1994: "Verbundtragwerke", en1995: "Holztragwerke", en1996: "Mauerwerksbauten",
  en1997: "Geotechnische Bemessung", en1998: "Erdbebensicherheit", en1999: "Aluminiumtragwerke",
  iso16757: "Produktdaten der Gebäudetechnik", vdi3805: "Produktdatenaustausch",
};

/** 🗣️ The norm card tagline in the chosen language, retaining the catalog text in English. */
export function normsTagline(variant: string, english: string, locale: ShellLocale): string {
  return locale === "de" ? GERMAN_TAGLINES[variant] ?? english : english;
}
