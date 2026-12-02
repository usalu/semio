/** 🔠️ The English bundle: every part of the site's own texts, merged; keys are unique across parts. @see ../🟦️.ts — the translator */
import { CORE_EN } from "./🧱️core.ts";
import { PLAY_EN } from "./🎮️play.ts";

export const ENGLISH = { ...CORE_EN, ...PLAY_EN } as const;
