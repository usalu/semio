// #region 🧲️Header
// 💻️ framework/ui/elements/🔘️Radio/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import { reportMissingName } from "../🏷️Label/🚨️missing-name/🟦️.ts";
import * as React from "react";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { SharedBorderRow, type SharedBorderRowProps } from "../🪢️SharedBorderRow/🟦️.tsx";
// #endregion 🔌️Adapters

// #region 🔘️Radio
/** 🔘️ Props of {@link RadioGroup}: the cells of one choice. `orientation` is the direction the cells follow each other; the group is named by `aria-label` or `aria-labelledby`. */
interface RadioGroupBaseProps extends Omit<SharedBorderRowProps, "as" | "defaultValue" | "onChange" | "orientation" | "overlay" | "role" | "aria-label" | "aria-labelledby"> {
  readonly name?: string;
  readonly value?: string;
  readonly defaultValue?: string;
  readonly onValueChange?: (value: string) => void;
  readonly orientation?: "horizontal" | "vertical";
  readonly disabled?: boolean;
  readonly required?: boolean;
}

/** 📛️ A radio group is always named: by its own text or by a visible element. */
export type RadioGroupProps = RadioGroupBaseProps & ({ readonly "aria-label": string; readonly "aria-labelledby"?: string } | { readonly "aria-label"?: string; readonly "aria-labelledby": string });

/** 🔘️ Props of {@link Radio}: one cell. `description` is a second line in muted ink; `reason` explains a disabled cell in a second line and is read by assistive technology. */
export interface RadioProps extends Omit<React.ComponentProps<"label">, "children" | "onChange" | "ref"> {
  readonly value: string;
  readonly label: React.ReactNode;
  readonly description?: React.ReactNode;
  readonly reason?: React.ReactNode;
  readonly disabled?: boolean;
  readonly icon?: React.ReactNode;
  readonly inputRef?: React.Ref<HTMLInputElement>;
}

interface RadioGroupState {
  readonly name: string;
  readonly value: string | undefined;
  readonly tabStop: string | undefined;
  readonly disabled: boolean;
  readonly required: boolean;
  readonly select: (value: string) => void;
}

const RadioGroupContext = React.createContext<RadioGroupState | null>(null);

const enabledRadios = (group: HTMLElement): HTMLInputElement[] => [...group.querySelectorAll<HTMLInputElement>('input[type="radio"][data-slot="radio-input"]:not(:disabled)')];

/**
 * 🔘️ A radio choice as a {@link SharedBorderRow}: native radios in cells that share one hairline, the chosen cell carries the active border (`data-state="active"`).
 * Keyboard follows the APG radio pattern: one tab stop (the chosen radio, else the first enabled), arrows move and choose (wrapping, mirrored in right-to-left), Space chooses the focused radio.
 *
 * @see https://www.w3.org/WAI/ARIA/apg/patterns/radio/
 * @see ../🪢️SharedBorderRow/🟦️.tsx
 */
export function RadioGroup({ name, value, defaultValue, onValueChange, orientation = "vertical", disabled = false, required = false, className, children, onKeyDown, ...props }: RadioGroupProps) {
  if (!props["aria-label"]?.trim() && !props["aria-labelledby"]?.trim()) reportMissingName("RadioGroup has no accessible name: pass aria-label or aria-labelledby");
  const generated = React.useId();
  const [uncontrolled, setUncontrolled] = React.useState(defaultValue);
  const current = value ?? uncontrolled;
  const [tabStop, setTabStop] = React.useState<string | undefined>();
  const ref = React.useRef<HTMLElement | null>(null);
  React.useLayoutEffect(() => {
    const radios = ref.current ? enabledRadios(ref.current) : [];
    const next = (radios.find(radio => radio.value === current) ?? radios[0])?.value;
    setTabStop(previous => (previous === next ? previous : next));
  });
  const select = React.useCallback((next: string) => {
    if (value === undefined) setUncontrolled(next);
    if (next !== current) onValueChange?.(next);
  }, [current, onValueChange, value]);
  const handleKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    onKeyDown?.(event);
    if (event.defaultPrevented || disabled) return;
    const rtl = getComputedStyle(event.currentTarget).direction === "rtl";
    const forward = orientation === "vertical" ? ["ArrowDown", "ArrowRight"] : [rtl ? "ArrowLeft" : "ArrowRight", "ArrowDown"];
    const backward = orientation === "vertical" ? ["ArrowUp", "ArrowLeft"] : [rtl ? "ArrowRight" : "ArrowLeft", "ArrowUp"];
    const step = forward.includes(event.key) ? 1 : backward.includes(event.key) ? -1 : 0;
    if (!step) return;
    const radios = enabledRadios(event.currentTarget);
    const from = radios.findIndex(radio => radio === event.target);
    if (!radios.length || from < 0) return;
    event.preventDefault();
    const target = radios[(from + step + radios.length) % radios.length]!;
    target.focus();
    select(target.value);
  };
  const state = React.useMemo<RadioGroupState>(() => ({ name: name ?? generated, value: current, tabStop, disabled, required, select }), [current, disabled, generated, name, required, select, tabStop]);
  return (
    <RadioGroupContext.Provider value={state}>
      <SharedBorderRow
        {...props}
        ref={ref}
        role="radiogroup"
        aria-orientation={orientation}
        aria-disabled={disabled || undefined}
        aria-required={required || undefined}
        orientation={orientation}
        data-slot="radio-group"
        className={className}
        onKeyDown={handleKeyDown}
      >
        {children}
      </SharedBorderRow>
    </RadioGroupContext.Provider>
  );
}

/** 🔘️ One radio cell: a `<label>` cell around a native `input[type=radio]` (the square mark), the label and an optional description. Must sit inside a {@link RadioGroup}. */
export function Radio({ value, label, description, reason, disabled: ownDisabled = false, icon, inputRef, className, id, ...props }: RadioProps) {
  const group = React.useContext(RadioGroupContext);
  if (!group) throw new Error("Radio must be rendered inside a RadioGroup.");
  const generated = React.useId();
  const base = id ?? generated;
  const disabled = ownDisabled || group.disabled;
  const checked = group.value === value;
  const note = disabled && reason ? reason : description;
  const noteId = note ? `${base}-note` : undefined;
  return (
    <label
      {...props}
      id={id}
      data-slot="radio"
      data-shared-border-cell=""
      data-state={checked ? "active" : "inactive"}
      data-disabled={disabled ? "" : undefined}
      className={cn("flex min-w-0 flex-1 items-start gap-double px-single py-1 text-xs", disabled ? "cursor-not-allowed text-muted-foreground" : "cursor-selectable", className)}
    >
      <input
        ref={inputRef}
        type="radio"
        data-slot="radio-input"
        name={group.name}
        value={value}
        checked={checked}
        disabled={disabled}
        required={group.required}
        aria-checked={checked}
        aria-labelledby={`${base}-label`}
        aria-describedby={noteId}
        tabIndex={group.tabStop === value ? 0 : -1}
        onChange={() => group.select(value)}
      />
      {icon ? <span data-slot="radio-icon" aria-hidden="true" className="flex shrink-0 items-center">{icon}</span> : null}
      <span data-slot="radio-text" className="flex min-w-0 flex-col gap-0">
        <span id={`${base}-label`} data-slot="radio-label" className="min-w-0 [overflow-wrap:anywhere] text-foreground">{label}</span>
        {note ? <span id={noteId} data-slot="radio-description" className="min-w-0 [overflow-wrap:anywhere] text-muted-foreground">{note}</span> : null}
      </span>
    </label>
  );
}
// #endregion 🔘️Radio
