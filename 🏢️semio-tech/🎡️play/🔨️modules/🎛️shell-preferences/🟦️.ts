/** 🎛️ What a page around a shell follows of the preferences chosen inside it.
 * @see ../../⚛️play-shell.tsx */
import { subscribeUiPreferences } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎚️UiPreferences/🟦️.ts";
import type { StoragePort } from "@semio-tech/framework";

export type ShellPagePreferences = Readonly<{ locale: "en" | "de" | null; appearance: "light" | "dark" | "system" }>;

/** 📡️ Reports the language and appearance of every preference change in `storage`; returns the unsubscribe. */
export function followShellPreferencesV1(storage: StoragePort, report: (preferences: ShellPagePreferences) => void): () => void {
  return subscribeUiPreferences(storage, ({ locale, appearance }) => void report({ locale: locale === "en" || locale === "de" ? locale : null, appearance: appearance ?? "system" }));
}
