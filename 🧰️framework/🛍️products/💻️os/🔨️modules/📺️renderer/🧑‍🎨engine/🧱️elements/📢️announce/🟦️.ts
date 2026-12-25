/** 📢️ One polite, visually hidden live region for shell events that leave no visible message: undo, redo and tool changes. */

import { localizedLabelTextV1 } from "../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
let region: HTMLElement | null = null;

/** 🗣️ Speaks `text`; an identical repeat is spoken again. */
export function announceV1(text: string): void {
  if (typeof document === "undefined" || !text) return;
  if (!region?.isConnected) {
    region = document.createElement("div");
    region.setAttribute("role", "status");
    region.setAttribute("aria-live", "polite");
    region.setAttribute("data-semio-announcer", "");
    region.className = "sr-only";
    document.body.appendChild(region);
  }
  region.textContent = region.textContent === text ? `${text}\u00a0` : text;
}

/** ⏪️ The spoken confirmation of a history verb, `null` for every other action. */
export function historyAnnouncementV1(action: string, locale: string): string | null {
  if (action !== "undo" && action !== "redo") return null;
  return localizedLabelTextV1(action === "undo" ? { en: "Undo", de: "Rückgängig" } : { en: "Redo", de: "Wiederholen" }, locale);
}
