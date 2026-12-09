// #region 🧲️Header
// 💻️ framework/ui/elements/🌳️Tree/🗜️value-controls/component.ts
// 2026 Ueli Saluz <ueli@semio-tech.com>
// Licensed under LGPL-3.0-or-later.
// #endregion 🧲️Header

// #region 🗜️TreeValueControls
/** 📏️ Narrowest width, in px, a text input in a tree value column keeps before its row is clipped; the wgpu twin is `TREE_VALUE_INPUT_MIN`. */
export const TREE_VALUE_INPUT_MIN_PX = 48;

/** 🔘️ One control of a tree value column: buttons carry the width of their caption beside the icon and of the icon cell alone, inputs flex. */
export type TreeValueControl = Readonly<{ kind: "input" | "button"; captionPx: number; iconPx: number }>;

/** 🧮️ The value column's presentation: whether buttons keep their captions and how wide the first input ends up. */
export type TreeValueControlsPresentation = Readonly<{ captionsVisible: boolean; inputWidthPx: number | null }>;

/** 🧾️ The language-agnostic case shape of `🖱️ui/🧪️tests/🧫️fixtures/🗜️tree-value-controls/🔣️.json`, shared with the Rust law. */
export type TreeValueControlsCase = Readonly<{
  name: string;
  columnWidthPx: number;
  gapPx: number;
  labels: "full" | "icons";
  controls: readonly TreeValueControl[];
  expect: Readonly<{ captionsVisible: boolean; inputWidthPx: number | null }>;
}>;

/** 📐️ Width the controls need with every caption shown: each input at its minimum, each button at its caption width, plus the gaps. */
export function treeValueControlsNeedPx(controls: readonly TreeValueControl[], gapPx: number): number {
  const sum = controls.reduce((total, control) => total + (control.kind === "input" ? TREE_VALUE_INPUT_MIN_PX : control.captionPx), 0);
  return sum + gapPx * Math.max(0, controls.length - 1);
}

/** 🗜️ Buttons degrade to icon cells before an input shrinks below {@link TREE_VALUE_INPUT_MIN_PX}; inputs share what the buttons leave, never less than the minimum. */
export function resolveTreeValueControls(columnWidthPx: number, controls: readonly TreeValueControl[], gapPx: number, labels: "full" | "icons"): TreeValueControlsPresentation {
  const hasCaptions = labels === "full" && controls.some((control) => control.kind === "button" && control.captionPx > control.iconPx);
  const captionsVisible = labels === "full" && (!hasCaptions || treeValueControlsNeedPx(controls, gapPx) <= columnWidthPx);
  const inputs = controls.filter((control) => control.kind === "input").length;
  if (inputs === 0) return { captionsVisible, inputWidthPx: null };
  const buttons = controls.reduce((total, control) => total + (control.kind === "button" ? (captionsVisible ? control.captionPx : control.iconPx) : 0), 0);
  const remaining = columnWidthPx - buttons - gapPx * Math.max(0, controls.length - 1);
  return { captionsVisible, inputWidthPx: Math.max(TREE_VALUE_INPUT_MIN_PX, remaining / inputs) };
}
// #endregion 🗜️TreeValueControls
