// #region 🧲️Header
// 💻️ framework/ui/elements/🎛️ToggleGroup/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// 2026 Kinan Sarakbi <kinan.sarak@gmail.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import { useSharedBorderFrameRef } from "../🗂️WindowChrome/shared-border.ts";
import { useSharedBorderWrap } from "../🪢️SharedBorderRow/🟦️.tsx";
import * as React from "react";
import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { styleVariants } from "../../🔨️modules/🧬️style-variants/🟦️.ts";
import { surfaceClass } from "../../🔨️modules/🌈️surface-presentation/🟦️.ts";
import { ControlHotkeyBadge } from "../../🔨️modules/⌨️control-hotkey-presentation/🟦️.tsx";
import { chromeControlGroupClass, chromeControlGroupSiblingDividerClass, chromeControlItemClass, chromeControlItemOnClass } from "../../🔨️modules/🎛️chrome-control-presentation/🟦️.ts";
import { type Level, useLevel } from "../🌈️Surface/🟦️.tsx";
import { Label, useControlLabels } from "../🏷️Label/🟦️.tsx";
import { renderControlIcon, type ControlIcon } from "../🔣️Icons/🟦️.tsx";
// #endregion 🔌️Adapters

// #region 🎛️Contracts
type ToggleGroupOrientation = "horizontal" | "vertical";
type ToggleGroupDirection = "ltr" | "rtl";

interface ToggleGroupItemProps extends Omit<React.ButtonHTMLAttributes<HTMLButtonElement>, "children" | "value"> {
  id?: string;
  icon: ControlIcon;
  text?: string;
  action?: React.ReactNode;
  value: string;
  ref?: React.Ref<HTMLButtonElement>;
}

interface ToggleGroupBaseProps extends Omit<React.HTMLAttributes<HTMLDivElement>, "defaultValue" | "dir" | "onChange"> {
  id?: string;
  showLabel?: boolean;
  items: ToggleGroupItemProps[];
  disabled?: boolean;
  orientation?: ToggleGroupOrientation;
  dir?: ToggleGroupDirection;
  loop?: boolean;
  rovingFocus?: boolean;
  /** 🪢️ Lets the items break into lines that share one hairline across lines (see `useSharedBorderWrap`); meant for a group placed as a cell of a `SharedBorderRow`. */
  wrap?: boolean;
  ref?: React.Ref<HTMLDivElement>;
}

interface ToggleGroupSingleProps extends ToggleGroupBaseProps {
  kind?: "single";
  /** 📻️ `toggle` (the default): pressed buttons, the pressed one presses off. `radio`: one choice among mutually exclusive
   * options — a `radiogroup` of `radio` items whose arrow keys move the choice with the focus, whose chosen option is the
   * group's one Tab stop and cannot be pressed off (a segmented choice). */
  semantics?: "toggle" | "radio";
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
}

interface ToggleGroupMultipleProps extends ToggleGroupBaseProps {
  kind: "multiple";
  value?: string[];
  defaultValue?: string[];
  onValueChange?: (value: string[]) => void;
}

type ToggleGroupProps = ToggleGroupSingleProps | ToggleGroupMultipleProps;

interface ToggleGroupContextValue {
  level: Level;
  radio: boolean;
  wrapped: boolean;
  disabled: boolean;
  orientation: ToggleGroupOrientation;
  dir: ToggleGroupDirection;
  loop: boolean;
  rovingFocus: boolean;
  focusValue: string | undefined;
  selected: ReadonlySet<string>;
  activate: (value: string) => void;
  moveFocus: (event: React.KeyboardEvent<HTMLButtonElement>, value: string) => void;
  setFocusValue: (value: string) => void;
}
// #endregion 🎛️Contracts

// #region 🎛️ToggleGroup
const toggleVariants = styleVariants(cn(chromeControlItemClass, chromeControlItemOnClass));
const ToggleGroupContext = reactHostPort.createContext<ToggleGroupContextValue | null>(null);

/** 🧭️ Picks the closest enabled control on the adjacent visible line, measured after any pane resize. */
function adjacentToggleLine(buttons: readonly HTMLButtonElement[], current: HTMLButtonElement, direction: 1 | -1, loop: boolean) {
  const origin = current.getBoundingClientRect();
  const center = origin.left + origin.width / 2;
  let best: HTMLButtonElement | undefined;
  let line: number | undefined;
  let distance = Infinity;
  for (const button of buttons) {
    const rect = button.getBoundingClientRect();
    const delta = (rect.top - origin.top) * direction;
    if (!rect.width || !rect.height || Math.abs(delta) <= 1) continue;
    const offset = Math.abs(rect.left + rect.width / 2 - center);
    const closerLine = line === undefined || (delta > 0 && line < 0) || (Math.sign(delta) === Math.sign(line) && delta < line);
    if (closerLine || (delta === line && offset < distance)) {
      best = button;
      line = delta;
      distance = offset;
    }
  }
  return !loop && line !== undefined && line < 0 ? current : best;
}

/** 🎛️ Owns exact single/multiple selection and independent roving focus. */
function ToggleGroup(props: ToggleGroupProps) {
  const { className, id, showLabel, items, kind = "single", disabled = false, orientation = "horizontal", dir = "ltr", loop = true, rovingFocus = true, wrap = false, ref, ...rootProps } = props;
  const frameRef = useSharedBorderFrameRef(ref);
  const rootRef = React.useRef<HTMLElement | null>(null);
  const wrapped = wrap && orientation === "horizontal";
  useSharedBorderWrap(rootRef, wrapped);
  const borderRef = React.useCallback((node: HTMLDivElement | null) => {
    rootRef.current = node;
    return frameRef(node);
  }, [frameRef]);
  const level = useLevel();
  const isMultiple = kind === "multiple";
  const radio = !isMultiple && (props as ToggleGroupSingleProps).semantics === "radio";
  const controlled = props.value !== undefined;
  const [uncontrolledSingle, setUncontrolledSingle] = React.useState<string | undefined>(() => (kind === "single" ? (props as ToggleGroupSingleProps).defaultValue : undefined));
  const [uncontrolledMultiple, setUncontrolledMultiple] = React.useState<string[]>(() => (kind === "multiple" ? ((props as ToggleGroupMultipleProps).defaultValue ?? []) : []));
  const singleValue = isMultiple ? undefined : controlled ? (props as ToggleGroupSingleProps).value : uncontrolledSingle;
  const multipleValue = isMultiple ? (controlled ? ((props as ToggleGroupMultipleProps).value ?? []) : uncontrolledMultiple) : [];
  const selected = React.useMemo<ReadonlySet<string>>(() => new Set<string>(isMultiple ? multipleValue : singleValue ? [singleValue] : []), [isMultiple, multipleValue, singleValue]);
  const enabledItems = React.useMemo(() => items.filter((item) => !disabled && !item.disabled), [disabled, items]);
  const [focusValue, setFocusValue] = React.useState(() => enabledItems.find((item) => selected.has(item.value))?.value ?? enabledItems[0]?.value);

  React.useEffect(() => {
    if (focusValue && enabledItems.some((item) => item.value === focusValue)) return;
    setFocusValue(enabledItems.find((item) => selected.has(item.value))?.value ?? enabledItems[0]?.value);
  }, [enabledItems, focusValue, selected]);

  const activate = React.useCallback(
    (itemValue: string) => {
      if (disabled) return;
      if (isMultiple) {
        const next = selected.has(itemValue) ? multipleValue.filter((entry) => entry !== itemValue) : [...multipleValue, itemValue];
        if (!controlled) setUncontrolledMultiple(next);
        (props as ToggleGroupMultipleProps).onValueChange?.(next);
        return;
      }
      if (radio && singleValue === itemValue) return;
      const next = singleValue === itemValue ? "" : itemValue;
      if (!controlled) setUncontrolledSingle(next);
      (props as ToggleGroupSingleProps).onValueChange?.(next);
    },
    [controlled, disabled, isMultiple, multipleValue, props, radio, selected, singleValue],
  );
  const moveFocus = React.useCallback(
    (event: React.KeyboardEvent<HTMLButtonElement>, itemValue: string) => {
      if (!rovingFocus || event.target !== event.currentTarget) return;
      const previousKey = orientation === "vertical" ? "ArrowUp" : dir === "rtl" ? "ArrowRight" : "ArrowLeft";
      const nextKey = orientation === "vertical" ? "ArrowDown" : dir === "rtl" ? "ArrowLeft" : "ArrowRight";
      const crossPreviousKey = radio ? (orientation === "vertical" ? "ArrowLeft" : "ArrowUp") : previousKey;
      const crossNextKey = radio ? (orientation === "vertical" ? "ArrowRight" : "ArrowDown") : nextKey;
      const across = wrapped && (event.key === "ArrowUp" || event.key === "ArrowDown");
      if (!across && ![previousKey, nextKey, crossPreviousKey, crossNextKey, "Home", "End"].includes(event.key)) return;
      const buttons = Array.from(rootRef.current?.querySelectorAll<HTMLButtonElement>(':scope > [data-slot="toggle-group-item-shell"] > [data-slot="toggle-group-item"]:not(:disabled):not([hidden])') ?? []);
      const currentIndex = buttons.indexOf(event.currentTarget);
      if (currentIndex < 0) return;
      let next = across ? adjacentToggleLine(buttons, event.currentTarget, event.key === "ArrowUp" ? -1 : 1, loop) : undefined;
      if (!next && (!across || radio)) {
        const index = event.key === "Home" ? 0 : event.key === "End" ? buttons.length - 1 : event.key === previousKey || event.key === crossPreviousKey ? currentIndex - 1 : currentIndex + 1;
        next = buttons[loop ? (index + buttons.length) % buttons.length : index];
      }
      const nextValue = next?.dataset.toggleValue;
      if (!next || nextValue === undefined || nextValue === itemValue) return;
      event.preventDefault();
      next.focus();
      setFocusValue(nextValue);
      if (radio) activate(nextValue);
    },
    [activate, dir, loop, orientation, radio, rovingFocus, wrapped],
  );
  const context = React.useMemo<ToggleGroupContextValue>(
    () => ({ level, radio, wrapped, disabled, orientation, dir, loop, rovingFocus, focusValue: (radio ? enabledItems.find((item) => selected.has(item.value))?.value : undefined) ?? focusValue, selected, activate, moveFocus, setFocusValue }),
    [activate, dir, disabled, enabledItems, focusValue, level, loop, moveFocus, orientation, radio, rovingFocus, selected, wrapped],
  );
  const rootSelection = selected.size > 0 ? "on" : "off";
  const { value: _value, defaultValue: _defaultValue, onValueChange: _onValueChange, semantics: _semantics, ...htmlProps } = rootProps as ToggleGroupBaseProps & { value?: unknown; defaultValue?: unknown; onValueChange?: unknown; semantics?: unknown };
  const element = (
    <div
      {...htmlProps}
      ref={borderRef}
      id={id}
      role={radio ? "radiogroup" : "group"}
      dir={dir}
      aria-disabled={disabled || undefined}
      data-slot="toggle-group"
      data-shared-border-wrap={wrapped ? "" : undefined}
      data-shared-border-frame=""
      data-shared-border-edges="top right bottom left"
      data-detail-panel-control="fit"
      data-selection={rootSelection}
      data-disabled={disabled ? "" : undefined}
      data-orientation={orientation}
      className={cn(chromeControlGroupClass, "relative group/toggle-group has-[_[data-slot=inline-label]]:overflow-visible", orientation === "vertical" && "flex-col h-auto [&>*]:min-h-medium", wrapped && "flex-wrap h-auto [&>*]:min-h-medium", className)}
    >
      <ToggleGroupContext.Provider value={context}>
        {items.map((item) => (
          <ToggleGroupItem key={item.value} {...item} id={item.id ?? (id ? `${id}-${item.value}` : undefined)} />
        ))}
      </ToggleGroupContext.Provider>
    </div>
  );
  return showLabel && id ? (
    <Label id={id} labelElementId={`${id}-label`}>
      {element}
    </Label>
  ) : (
    element
  );
}

/** 🔘 Renders one owned native toggle with any secondary action as a sibling control. */
function ToggleGroupItem({ className, id, icon, text, action, value, disabled = false, ref, onClick, onFocus, onKeyDown, "aria-label": suppliedAriaLabel, title: suppliedTitle, ...props }: ToggleGroupItemProps) {
  const context = reactHostPort.useContext(ToggleGroupContext);
  if (!context) throw new Error("ToggleGroupItem must be rendered inside ToggleGroup");
  const itemDisabled = context.disabled || disabled;
  const pressed = context.selected.has(value);
  const level = context.level ?? "base";
  const { inlineText, accessibleLabel, tooltipText } = useControlLabels(id, text);
  const ariaLabel = suppliedAriaLabel ?? (inlineText ? undefined : accessibleLabel);
  const title = suppliedTitle ?? tooltipText;
  return (
    <div data-slot="toggle-group-item-shell" data-shared-border-cell="" data-shared-border-group={action ? "" : undefined} data-orientation={action ? "horizontal" : context.orientation} className={cn("flex min-w-0 items-stretch", action ? "shrink-0" : inlineText ? "w-auto shrink-0" : context.wrapped ? "flex-auto min-w-medium" : "flex-1", chromeControlGroupSiblingDividerClass)}>
      <button
        {...props}
        ref={ref}
        type="button"
        id={id}
        disabled={itemDisabled}
        aria-label={ariaLabel}
        role={context.radio ? "radio" : undefined}
        aria-checked={context.radio ? pressed : undefined}
        aria-pressed={context.radio ? undefined : pressed}
        title={title}
        tabIndex={itemDisabled ? -1 : context.rovingFocus ? (context.focusValue === value ? 0 : -1) : props.tabIndex}
        data-slot="toggle-group-item"
        data-toggle-value={value}
        data-level={level}
        data-state={pressed ? "on" : "off"}
        data-disabled={itemDisabled ? "" : undefined}
        data-orientation={context.orientation}
        data-shared-border-cell={action ? "" : undefined}
        className={cn(
          toggleVariants(),
          inlineText ? "w-auto shrink-0 grow focus:z-panel focus-visible:z-panel" : "min-w-medium flex-1 shrink-0 focus:z-panel focus-visible:z-panel",
          (inlineText || action) && "flex items-center gap-single py-single px-double aspect-auto",
          inlineText && "w-auto",
          inlineText && context.wrapped && "min-w-0 shrink whitespace-normal",
          className,
        )}
        onClick={(event) => {
          onClick?.(event);
          if (!event.defaultPrevented && !itemDisabled) context.activate(value);
        }}
        onFocus={(event) => {
          onFocus?.(event);
          if (!event.defaultPrevented && !itemDisabled) context.setFocusValue(value);
        }}
        onKeyDown={(event) => {
          onKeyDown?.(event);
          if (!event.defaultPrevented && !itemDisabled) context.moveFocus(event, value);
        }}
      >
        {inlineText ? (
          <span data-slot="inline-label" className={cn("text-xs", context.wrapped ? "min-w-0 whitespace-normal [overflow-wrap:anywhere]" : "whitespace-nowrap")}>
            {inlineText}
          </span>
        ) : null}
        <ControlHotkeyBadge id={id} allowInline={Boolean(inlineText)} />
        <span className={action ? "flex-1 flex items-center justify-center" : undefined}>{renderControlIcon(icon)}</span>
      </button>
      {action ? (
        <div data-slot="toggle-group-item-action" data-shared-border-cell="" data-shared-border-cells="" data-orientation="horizontal" aria-disabled={itemDisabled || undefined} className={cn("flex items-center justify-center min-w-medium self-stretch shrink-0", surfaceClass)}>
          {action}
        </div>
      ) : null}
    </div>
  );
}

export { ToggleGroup, ToggleGroupItem };
export type { ToggleGroupProps, ToggleGroupSingleProps, ToggleGroupMultipleProps, ToggleGroupItemProps, ToggleGroupOrientation, ToggleGroupDirection };
// #endregion 🎛️ToggleGroup
