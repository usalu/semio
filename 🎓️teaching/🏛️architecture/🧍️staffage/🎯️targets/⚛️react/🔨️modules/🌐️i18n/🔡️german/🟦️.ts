/** 🔡️ The German bundle: every part of the app's own texts, merged; the compiler checks it against English key for key. @see ../🟦️.ts — the translator */
import type { ENGLISH } from "../🔠️english/🟦️.ts";
import { COLLECTIONS_DE } from "./⭐️collections.ts";
import { COMPARE_DE } from "./⚖️compare.ts";
import { CORE_DE } from "./🧱️core.ts";
import { DETAIL_DE } from "./📖️detail.ts";
import { MODEL_DE } from "./🧊️model.ts";
import { PLAYGROUND_DE } from "./🧪️playground.ts";
import { SEASON_DE } from "./🌍️season.ts";
import { STYLE_DE } from "./🎭️style.ts";
import { VIEWER_DE } from "./🎛️viewer.ts";
import { VIEWPOINTS_DE } from "./🔭️viewpoints.ts";

export const GERMAN: Record<keyof typeof ENGLISH, string> = { ...CORE_DE, ...COLLECTIONS_DE, ...COMPARE_DE, ...DETAIL_DE, ...MODEL_DE, ...PLAYGROUND_DE, ...SEASON_DE, ...STYLE_DE, ...VIEWER_DE, ...VIEWPOINTS_DE };
