/** 🌐️ The words of the playback bar in English and German; a locale with neither reads both.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | rig}.
 */
import { localizedTextsV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

export type RigLabels = {
  readonly bar: string;
  readonly clip: string;
  readonly unnamedClip: string;
  readonly play: string;
  readonly pause: string;
  readonly stop: string;
  readonly back: string;
  readonly forward: string;
  readonly time: string;
  readonly seconds: string;
  readonly speed: string;
  readonly loop: string;
  readonly camera: string;
  readonly freeView: string;
  readonly unnamedCamera: string;
};

const LABELS: Readonly<Record<"en" | "de", RigLabels>> = {
  en: { bar: "Animation and cameras", clip: "Animation clip", unnamedClip: "Animation", play: "Play (Space)", pause: "Pause (Space)", stop: "Stop and return to rest pose", back: "Previous frame", forward: "Next frame", time: "Time", seconds: "seconds", speed: "Speed", loop: "Loop", camera: "Camera", freeView: "Free view", unnamedCamera: "Camera" },
  de: { bar: "Animation und Kameras", clip: "Animationsclip", unnamedClip: "Animation", play: "Abspielen (Leertaste)", pause: "Anhalten (Leertaste)", stop: "Stoppen und zur Ruhepose zurückkehren", back: "Voriges Bild", forward: "Nächstes Bild", time: "Zeit", seconds: "Sekunden", speed: "Tempo", loop: "Wiederholen", camera: "Kamera", freeView: "Freie Ansicht", unnamedCamera: "Kamera" },
};

export function rigLabels(locale: string): RigLabels {
  return localizedTextsV1<keyof RigLabels>(LABELS, locale);
}

/** 🔢️ A number to hundredths as the reader writes it. */
export function rigNumberText(value: number, locale: string, fraction = 2): string {
  return new Intl.NumberFormat(locale.replaceAll("_", "-") || undefined, { minimumFractionDigits: fraction, maximumFractionDigits: 2 }).format(value);
}

/** ⏱️ A time span as the reader writes numbers, to hundredths of a second. */
export function rigTimeText(seconds: number, duration: number, locale: string): string {
  return `${rigNumberText(seconds, locale)} / ${rigNumberText(duration, locale)} s`;
}
