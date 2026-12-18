/** 🔘️ The cells of the bars: one button of a shared-border row, an icon and its word. The row's hairline is its edge, selection and expansion are border states (`aria-pressed`, `aria-current`, `aria-expanded`), and a word that does not fit the width is hidden visually while it stays the accessible name.
 *
 * @see ../../../🎨️styles/🔝️bars-and-status/🎨️.css — `.course-cell`
 * @see https://www.w3.org/WAI/WCAG22/Understanding/label-in-name.html — the name starts with the visible word
 */

import type { ButtonHTMLAttributes, ReactElement, ReactNode } from "react";
import { Icon, cn, type IconName } from "@semio-tech/ui-react/chrome";

/** 📏️ From which width the word of a cell shows beside its icon: always, from a tablet (768 px), from a laptop (1024 px), or never. */
export type CellWord = "always" | "tablet" | "laptop" | "never";

/** 🔘️ A cell of a bar: `label` names it, `children` replaces the shown word (a code that the label spells out). */
export function BarCell(props: Omit<ButtonHTMLAttributes<HTMLButtonElement>, "children"> & { readonly icon?: IconName; readonly label: string; readonly word?: CellWord; readonly children?: ReactNode }): ReactElement {
  const { icon, label, word = "laptop", className, children, ...rest } = props;
  return (
    <button type="button" data-shared-border-cell="" aria-label={label} title={label} className={cn("course-cell", className)} {...rest}>
      {icon === undefined ? null : <Icon icon={icon} size="small" />}
      <span data-word={word} className="course-cell-word">{children ?? label}</span>
    </button>
  );
}
