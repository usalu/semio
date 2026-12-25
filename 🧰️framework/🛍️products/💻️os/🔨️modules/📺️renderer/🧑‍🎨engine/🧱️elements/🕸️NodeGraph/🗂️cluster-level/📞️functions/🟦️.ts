/** 📞️ What a surface offers for the document's functions: a search section that calls one, and the level a call leads to.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | the cluster level}.
 */

import { localizedTextsV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import type { FlowCatalogueSection } from "../../🪄️catalogue-spotlight/🟦️.tsx";
import { calledFunction, type DocumentFunction } from "../🟦️.ts";
import words from "./🔣️.json";

/** 🔎️ One search section with a row per function; none without functions. */
export function functionSections(functions: readonly DocumentFunction[], language: string): FlowCatalogueSection[] {
  const text = localizedTextsV1<keyof typeof words.en>(words, language);
  if (functions.length === 0) return [];
  return [{ id: "functions", title: text.section, items: functions.map((entry) => ({ kind: "call", neuronKind: entry.id, name: entry.name, abbreviation: entry.name.slice(0, 3), icon: "emoji:📞️", summary: text.summary.replace("{name}", () => entry.name) })) }];
}

/** 🧭️ The path that opening `nodeId` of the level at `path` leads to: a call goes to its function, every other node one level in. */
export function openedPath(functions: readonly DocumentFunction[], levelHostSnapshotJson: string | undefined, path: readonly string[], nodeId: string): readonly string[] {
  let widgets: readonly Record<string, unknown>[] = [];
  try {
    widgets = (JSON.parse(levelHostSnapshotJson ?? "") as { readonly widgets?: readonly Record<string, unknown>[] }).widgets ?? [];
  } catch {
    widgets = [];
  }
  const called = calledFunction(widgets.find((widget) => widget.id === nodeId));
  return functions.find((entry) => entry.id === called)?.path ?? [...path, nodeId];
}

/** 🚪️ The level the document asks this surface to step to, as the JSON text of its path; `null` without a request. */
export function requestedLevel(capabilitiesJson: string | undefined): string | null {
  try {
    const path = (JSON.parse(capabilitiesJson ?? "") as { readonly openLevel?: unknown }).openLevel;
    return Array.isArray(path) && path.every((id) => typeof id === "string") ? JSON.stringify(path) : null;
  } catch {
    return null;
  }
}
