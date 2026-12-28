/** 🫥️ What an empty flow canvas offers someone who may edit it: searching for a first node, or opening the app's example.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}.
 */

import { SurfaceEmptyStateOverlayV1 } from "../../🈳️empty-state/🟦️.tsx";
import { catalogueText } from "../🧩️extension-texts/🟦️.ts";
import LABELS from "./🗣️labels/🔣️.json";

/** 🖐️ Touch search supplements the empty-root prompt on editable Flow scenes. */
export function touchSearchAvailable(editable: boolean, flow: boolean, inCluster: boolean, nodeCount: number): boolean {
  return editable && flow && (inCluster || nodeCount > 0);
}

/** 🔎️ A localized touch entry into the graph catalogue. */
export function GraphSearchButton({ language, onSearch }: Readonly<{ language: string; onSearch: () => void }>) {
  return <button data-shared-border-cell="" data-testid="flow-touch-search" type="button" className="hidden min-h-11 min-w-11 items-center justify-center bg-background px-3 py-1 text-sm text-foreground [@media(pointer:coarse)]:flex" onClick={onSearch}>{catalogueText(LABELS.search, language)}</button>;
}

/** 🫥️ Use graph search as the first action alongside the shared example and recent document controls. */
export function GraphEmptyHint({ language, onSearch }: Readonly<{ language: string; onSearch: () => void }>) {
  return <SurfaceEmptyStateOverlayV1 data-graph-empty-hint="" className="z-30" run={() => onSearch()} state={{
    message: catalogueText(LABELS.message, language),
    actions: [
      { action: "search", label: catalogueText(LABELS.search, language) },
      { action: "loadExample", label: catalogueText(LABELS.example, language) },
    ],
  }} />;
}
