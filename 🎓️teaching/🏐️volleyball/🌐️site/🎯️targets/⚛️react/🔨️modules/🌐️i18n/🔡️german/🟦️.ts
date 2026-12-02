/** 🔡️ The German bundle: every key of the English bundle, checked by the compiler. @see ../🟦️.ts — the translator */
import type { ENGLISH } from "../🔠️english/🟦️.ts";
import { CORE_DE } from "./🧱️core.ts";
import { PLAY_DE } from "./🎮️play.ts";

export const GERMAN: Record<keyof typeof ENGLISH, string> = { ...CORE_DE, ...PLAY_DE };
