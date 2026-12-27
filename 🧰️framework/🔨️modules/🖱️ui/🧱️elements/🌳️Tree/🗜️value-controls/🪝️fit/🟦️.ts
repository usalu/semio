// #region 🧲️Header
// 💻️ framework/ui/elements/🌳️Tree/🗜️value-controls/fit/hook.ts
// 2026 Ueli Saluz <ueli@semio-tech.com>
// Licensed under LGPL-3.0-or-later.
// #endregion 🧲️Header

// #region 🔌️Adapters
import * as React from "react";
import { reactHostPort } from "../../../🔌️Ports/⚛️react/🟦️.ts";
import { useUiDriver } from "../../../🚗️UiDriver/🟦️.tsx";
import { resolveTreeValueControls, TREE_VALUE_INPUT_MIN_PX, type TreeValueControl } from "../🟦️.ts";
// #endregion 🔌️Adapters

// #region 🪝️TreeValueControlsFit
/** 🎚️ Attribute the fit hook stamps on the value column: `full` shows button captions, `icons` collapses them to icon cells (CSS in `treeItemControlClassName`). */
export const TREE_VALUE_CAPTIONS_ATTRIBUTE = "data-captions";

const textInputSelector = "input:not([type=checkbox]):not([type=radio]):not([type=range]):not([type=hidden]):not([type=file]), textarea, select";
const buttonSelector = '[data-slot="button-group-item"]';

/** 🔭️ Reads the value column's controls with captions shown: buttons keep their natural width (they never shrink), inputs only count their minimum. */
export function readTreeValueControls(column: HTMLElement): { readonly controls: readonly TreeValueControl[]; readonly gapPx: number } {
  const buttons = Array.from(column.querySelectorAll<HTMLElement>(buttonSelector)).map((button): TreeValueControl => ({ kind: "button", captionPx: button.offsetWidth, iconPx: button.querySelector('[data-slot="inline-label"]') ? button.offsetHeight : button.offsetWidth }));
  const inputs = Array.from(column.querySelectorAll<HTMLElement>(textInputSelector)).map((): TreeValueControl => ({ kind: "input", captionPx: 0, iconPx: 0 }));
  const owner = column.querySelector<HTMLElement>(buttonSelector)?.parentElement ?? column;
  const gapPx = Number.parseFloat(getComputedStyle(owner).columnGap) || 0;
  return { controls: [...inputs, ...buttons], gapPx };
}

const pendingColumns = new Map<HTMLElement, Parameters<typeof resolveTreeValueControls>[3]>();

/** 📐️ Fits every column that asked, in three passes: all show their captions, then all are measured, then all take their verdict — so a whole tree costs one layout, not one per row. */
function fitPendingColumns(): void {
  const columns = [...pendingColumns].filter(([column]) => column.querySelector(`${buttonSelector}, ${textInputSelector}`) !== null);
  pendingColumns.clear();
  for (const [column] of columns) column.setAttribute(TREE_VALUE_CAPTIONS_ATTRIBUTE, "full");
  const fits = columns.map(([column, labels]) => {
    const { controls, gapPx } = readTreeValueControls(column);
    return [column, resolveTreeValueControls(Math.min(column.clientWidth, column.parentElement?.clientWidth || column.clientWidth), controls, gapPx, labels).captionsVisible] as const;
  });
  for (const [column, captionsVisible] of fits) column.setAttribute(TREE_VALUE_CAPTIONS_ATTRIBUTE, captionsVisible ? "full" : "icons");
}

/** 🗜️ Measure-based fit of one tree value column: buttons drop their captions before an input shrinks below {@link TREE_VALUE_INPUT_MIN_PX}. Reflows only on column resize or content change, and stamps the verdict as an attribute so React never re-renders. */
export function useTreeValueControlsFit(ref: React.RefObject<HTMLElement | null>): void {
  const labels = useUiDriver().labels;
  reactHostPort.useLayoutEffect(() => {
    const column = ref.current;
    if (!column) return;
    const apply = () => {
      if (pendingColumns.size === 0) queueMicrotask(fitPendingColumns);
      pendingColumns.set(column, labels);
    };
    apply();
    const resize = typeof ResizeObserver === "function" ? new ResizeObserver(apply) : undefined;
    resize?.observe(column);
    const mutate = typeof MutationObserver === "function" ? new MutationObserver(apply) : undefined;
    mutate?.observe(column, { childList: true, subtree: true, characterData: true });
    return () => {
      pendingColumns.delete(column);
      resize?.disconnect();
      mutate?.disconnect();
      pendingColumns.delete(column);
    };
  }, [ref, labels]);
}
// #endregion 🪝️TreeValueControlsFit
