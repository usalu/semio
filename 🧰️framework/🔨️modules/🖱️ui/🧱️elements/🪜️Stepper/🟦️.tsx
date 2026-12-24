// #region 🧲️Header
// 💻️ framework/ui/elements/🪜️Stepper/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// 2026 Kinan Sarakbi <kinan.sarak@gmail.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import * as React from "react";
import { useSharedBorderFrameRef } from "../🗂️WindowChrome/shared-border.ts";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";
import { formatNumber } from "../✏️Input/🟦️.tsx";
import { roundUiNumber } from "@semio-tech/ui-contract/presentation/number-format";
import { uiNumberCrossedBound, uiNumberDisplayText, uiNumberFieldKey, uiNumberKeyValue, uiNumberTypedValue, type SliderKey } from "@semio-tech/ui-contract/component";
import type { UiNumberLimits } from "@semio-tech/framework-manifest/ui-contract-and-canvas-types";
import { borderNormalClass } from "../../🔨️modules/📏️border-presentation/🟦️.ts";
import { uiFormControlBrowserDefaultProps } from "../../🔨️modules/📝️form-control-presentation/🟦️.ts";
import { type ElementProps } from "../../🔨️modules/🆔️element-identity/🟦️.ts";
import { useLabel, Label } from "../🏷️Label/🟦️.tsx";
import { RemoveIcon, AddIcon } from "../🔣️Icons/🟦️.tsx";
import { useInteractionCommands } from "../👻️PanelGhost/🟦️.tsx";
import { controlFieldValidation } from "../📝️Field/🔗️association/🟦️.ts";
// #endregion 🔌️Adapters

// #region 🏬️Stepper
// Numeric stepper with increment/decrement and drag adjustment.
// Consumers MUST provide min and max bounds.

/**
 * 🎚️ StepperProps holds the data fields for a StepperProps record.
 **/
interface StepperProps extends ElementProps {
  value?: number;
  defaultValue?: number;
  min?: number;
  max?: number;
  step?: number;
  /** 🔀️ Mixed-selection state: shows a blank/placeholder value instead of {@link value}, mirroring {@link Input}'s `mixed` prop. */
  mixed?: boolean;
  empty?: boolean;
  required?: boolean;
  /** 🎯️ Fraction digits shown and committed (`NumberStepperProps.precision`); every value is rounded by the shared law. */
  precision?: number;
  onChange?: (value: number) => void;
  onClear?: () => void;
  /** ➕️➖️ Relative-delta path for increment/decrement (click, drag, arrow keys); falls back to computing an absolute {@link onChange} when omitted. */
  onDelta?: (delta: number) => void;
  onPointerDown?: () => void;
  onPointerUp?: () => void;
  onPointerCancel?: () => void;
  interactionId?: string;
  showLabel?: boolean;
  /** 🏷️ The element naming the value field when an enclosing form owns the label (a staged dialog field). */
  "aria-labelledby"?: string;
  /** 🪧️ The value field's own name when no label element names it (an interpreted node's `accessibility.label`). */
  "aria-label"?: string;
  disabled?: boolean;
  /** 📍️ Detents (`NumberStepperProps.snaps`): the page keys stop on the first they reach (the shared keyboard law). */
  snapValues?: readonly number[];
  /** 🔁️ The field shows and reads `stored × displayFactor` (`NumberStepperProps.displayFactor`); a typed value is divided back by the shared law. */
  displayFactor?: number | null;
  /** 📐️ The unit shown beside the value (`NumberStepperProps.displayUnit`, else `unit`). */
  unit?: string | null;
  /** 🚧️ The hard range a typed value must keep (`NumberStepperProps.limits`; `min`/`max` themselves when absent): a crossing value is refused visibly with the bound's refusal and never dispatched. */
  limits?: UiNumberLimits | null;
  /** 🗣️ The spoken value (`aria-valuetext`) — the display text with its unit. */
  "aria-valuetext"?: string;
  /** 🧷️ The surrounding field's description, required and validity state ({@link ControlFieldState}). */
  "aria-describedby"?: string;
  "aria-required"?: boolean;
  "aria-invalid"?: boolean;
  "aria-errormessage"?: string;
}

/**
 * 🎛️ Numeric stepper with increment, decrement, and drag-to-adjust.
 **/
export const Stepper: React.FC<StepperProps> = ({ value, defaultValue = 0, min, max, step = 1, mixed, empty = false, required = false, precision, onChange, onClear, onDelta, onPointerDown, onPointerUp, onPointerCancel, interactionId, id, showLabel, "aria-labelledby": labelledBy, "aria-label": ariaLabel, "aria-valuetext": ariaValueText, "aria-describedby": describedBy, "aria-required": ariaRequired, "aria-invalid": ariaInvalid, "aria-errormessage": errorMessage, disabled = false, snapValues, displayFactor = null, unit = null, limits = null }) => {
  const borderRef = useSharedBorderFrameRef<HTMLDivElement>();
  const mixedLabel = useLabel("ui.common.mixedValues");
  const decrementLabel = useLabel("ui.tableStepper.decrement");
  const incrementLabel = useLabel("ui.tableStepper.increment");
  const borderClass = borderNormalClass;
  const [internalValue, setInternalValue] = reactHostPort.useState(value ?? defaultValue);
  const [isEditing, setIsEditing] = reactHostPort.useState(false);
  const [draft, setDraft] = reactHostPort.useState<string | null>(null);
  const [refusal, setRefusal] = reactHostPort.useState<{ readonly message: string | null } | null>(null);
  const snaps = reactHostPort.useMemo(() => snapValues ?? [], [snapValues]);
  const shownText = reactHostPort.useCallback((shown: number): string => (precision === undefined && displayFactor == null ? formatNumber(shown) : uiNumberDisplayText(shown, displayFactor, precision)), [displayFactor, precision]);
  const [hasBeenEdited, setHasBeenEdited] = reactHostPort.useState(false);
  const intervalRef = reactHostPort.useRef<NodeJS.Timeout | null>(null);
  const timeoutRef = reactHostPort.useRef<NodeJS.Timeout | null>(null);
  const commands = useInteractionCommands();
  const setActiveInteraction = commands?.setActiveInteraction;

  reactHostPort.useEffect(() => {
    if (value !== undefined) {
      setInternalValue(value);
    }
  }, [value]);

  const clampValue = reactHostPort.useCallback(
    (val: number): number => {
      let clampedValue = val;
      if (min !== undefined) clampedValue = Math.max(clampedValue, min);
      if (max !== undefined) clampedValue = Math.min(clampedValue, max);
      if (precision === undefined) return clampedValue;
      return displayFactor == null ? roundUiNumber(clampedValue, precision) : roundUiNumber(clampedValue * displayFactor, precision) / displayFactor;
    },
    [displayFactor, min, max, precision],
  );

  const updateValue = reactHostPort.useCallback(
    (newValue: number) => {
      const clampedValue = clampValue(newValue);
      setInternalValue(clampedValue);
      onChange?.(clampedValue);
    },
    [clampValue, onChange],
  );

  /** 🧮️➖️ Increment/decrement path: reports a relative delta via {@link onDelta} when provided (e.g. mixed-selection nudging), otherwise falls back to an absolute {@link onChange}. */
  const applyDelta = reactHostPort.useCallback(
    (increment: number) => {
      const clampedValue = clampValue(internalValue + increment);
      setInternalValue(clampedValue);
      if (onDelta) onDelta(increment);
      else onChange?.(clampedValue);
    },
    [internalValue, clampValue, onDelta, onChange],
  );

  const startContinuousChange = reactHostPort.useCallback(
    (increment: number) => {
      if (intervalRef.current) clearInterval(intervalRef.current);
      if (timeoutRef.current) clearTimeout(timeoutRef.current);

      timeoutRef.current = setTimeout(() => {
        intervalRef.current = setInterval(() => {
          setInternalValue((prev) => {
            const newValue = clampValue(prev + increment);
            return newValue;
          });
        }, 100);
      }, 500);
    },
    [clampValue, onChange],
  );

  const stopContinuousChange = reactHostPort.useCallback(() => {
    if (intervalRef.current) {
      clearInterval(intervalRef.current);
      intervalRef.current = null;
    }
    if (timeoutRef.current) {
      clearTimeout(timeoutRef.current);
      timeoutRef.current = null;
    }
  }, []);

  reactHostPort.useEffect(() => {
    return () => {
      stopContinuousChange();
    };
  }, [stopContinuousChange]);

  /** ⌨️ A typed value reads in display units: unreadable text or a value crossing a hard bound is refused (the draft kept, the
   * bound's refusal shown, nothing dispatched); an admitted one is dispatched exactly, never clamped. */
  const handleInputChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const text = e.target.value;
    setDraft(text);
    if (text === "" && !e.target.validity.badInput && onClear) {
      setRefusal(null);
      onClear();
      return;
    }
    const typed = Number(text.trim());
    if (text.trim() === "" || !Number.isFinite(typed)) {
      setRefusal({ message: null });
      return;
    }
    const stored = uiNumberTypedValue(typed, displayFactor, precision, [internalValue, ...snaps]);
    const crossed = uiNumberCrossedBound(stored, min, max, limits);
    if (crossed) {
      setRefusal({ message: crossed.refusal ?? null });
      return;
    }
    setRefusal(null);
    setInternalValue(stored);
    onChange?.(stored);
  };

  /** 🎹️ Arrows, page keys and Home/End through the shared keyboard law (`uiNumberFieldKey`: page keys jump to the next detent,
   * Home/End reach a bound the stepper has); every press reports — an absolute stepper the law's value (its bound again at the
   * bound), a relative one its step as a delta (an arrow) or the move (a page key, Home, End), so a mixed selection keeps
   * nudging past a bound it shows. */
  const handleKey = (key: SliderKey, large: boolean) => {
    const next = uiNumberKeyValue(internalValue, min ?? null, max ?? null, step, precision ?? null, displayFactor, snaps, key, large);
    setRefusal(null);
    setDraft(null);
    setInternalValue(next);
    if (onDelta) onDelta(key === "increment" || key === "decrement" ? (key === "increment" ? 1 : -1) * step * (large ? 10 : 1) : next - internalValue);
    else onChange?.(next);
  };

  const handleStepUp = () => {
    applyDelta(step);
  };

  const handleStepDown = () => {
    applyDelta(-step);
  };

  const handleMouseDown = (increment: number) => {
    return () => {
      if (!hasBeenEdited) setHasBeenEdited(true);
      if (interactionId && setActiveInteraction) setActiveInteraction(id, interactionId);
      if (!isEditing) {
        setIsEditing(true);
      }
      setDraft(null);
      setRefusal(null);
      onPointerDown?.();
      if (increment > 0) {
        handleStepUp();
      } else {
        handleStepDown();
      }
      startContinuousChange(increment);
    };
  };

  const handleMouseUp = () => {
    stopContinuousChange();
    if (interactionId && setActiveInteraction) setActiveInteraction(id, undefined);
    if (isEditing) {
      setIsEditing(false);
    }
    onPointerUp?.();
  };

  const handleMouseLeave = () => {
    stopContinuousChange();
    if (interactionId && setActiveInteraction) setActiveInteraction(id, undefined);
    if (isEditing) {
      setIsEditing(false);
    }
    onPointerCancel?.();
  };

  const canStepDown = !disabled && (min === undefined || internalValue > min);
  const canStepUp = !disabled && (max === undefined || internalValue < max);
  const displayedValue = Number.isFinite(internalValue) ? internalValue : defaultValue;
  const refusalId = id ? `${id.split(".").join("-")}-refusal` : undefined;

  const labelElementId = id ? `${id.split(".").join("-")}-label` : undefined;
  const { announce, ...validationAria } = controlFieldValidation({ "aria-describedby": describedBy, "aria-required": ariaRequired, "aria-invalid": ariaInvalid, "aria-errormessage": errorMessage }, !!refusal, refusalId, refusal?.message, errorMessage ? globalThis.document?.getElementById(errorMessage)?.textContent : undefined);


  const stepperGroup = (
    <div
      ref={borderRef}
      data-slot="stepper-group"
      data-shared-border-frame=""
      data-shared-border-edges="top right bottom left"
      aria-disabled={disabled || undefined}
      data-detail-panel-control="fill"
      className={cn("relative flex min-h-medium w-full min-w-0 items-stretch border", borderClass)}
    >
      <button
        data-slot="stepper-minus"
        data-shared-border-cell=""
        aria-label={decrementLabel}
        type="button"
        onMouseDown={handleMouseDown(-step)}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseLeave}
        onTouchStart={handleMouseDown(-step)}
        onTouchEnd={handleMouseUp}
        disabled={!canStepDown}
        className="flex w-medium shrink-0 self-stretch cursor-pointer items-center justify-center hover:bg-muted disabled:opacity-50 disabled:cursor-not-allowed focus:outline-none focus-visible:bg-muted"
      >
        <RemoveIcon className="size-tiny" />
      </button>
      <div data-shared-border-cell="" className="flex min-w-0 flex-1 items-stretch">
      <input
        type="number"
        data-slot="input"
        data-stepper-input="true"
        data-mixed={mixed ? "true" : undefined}
        placeholder={mixed && !hasBeenEdited ? mixedLabel || "—" : empty ? "—" : undefined}
        value={mixed && !hasBeenEdited ? "" : (draft ?? (empty ? "" : shownText(displayedValue)))}
        required={required}
        onChange={handleInputChange}
        onFocus={() => {
          if (!hasBeenEdited) setHasBeenEdited(true);
          if (!isEditing) {
            setIsEditing(true);
          }
          onPointerDown?.();
        }}
        onBlur={() => {
          if (isEditing) {
            setIsEditing(false);
          }
          if (!refusal) setDraft(null);
          onPointerUp?.();
        }}
        onKeyDown={(e) => {
          const lawKey = uiNumberFieldKey(e.key, e.shiftKey, min, max);
          if (lawKey !== null) {
            e.preventDefault();
            if (!isEditing) {
              setIsEditing(true);
            }
            handleKey(lawKey.key, lawKey.large);
          } else if (e.key === "Escape") {
            setRefusal(null);
            setDraft(null);
            if (isEditing) {
              setIsEditing(false);
              setInternalValue(value ?? defaultValue);
              (e.target as HTMLInputElement).blur();
            }
          } else if (e.key === "Enter") {
            if (isEditing) {
              setIsEditing(false);
              (e.target as HTMLInputElement).blur();
            }
          }
        }}
        className="file:text-element placeholder:text-muted-foreground text-element flex min-h-medium min-w-0 flex-1 border-0 bg-transparent px-double text-center text-base transition-[color,border-color] outline-none file:inline-flex file:h-medium file:border-0 file:bg-transparent file:text-sm file:font-medium disabled:cursor-not-allowed disabled:opacity-50 focus-visible:border-0 md:text-sm [&::-webkit-outer-spin-button]:appearance-none [&::-webkit-inner-spin-button]:appearance-none [-moz-appearance:textfield]"
        step={displayFactor == null ? step : step * displayFactor}
        min={min === undefined ? undefined : displayFactor == null ? min : min * displayFactor}
        max={max === undefined ? undefined : displayFactor == null ? max : max * displayFactor}
        disabled={disabled}
        aria-label={ariaLabel}
        aria-valuetext={ariaValueText}
        {...validationAria}
        aria-labelledby={labelledBy ?? (showLabel && ariaLabel === undefined ? labelElementId : undefined)}
        id={id}
        inputMode="decimal"
        {...uiFormControlBrowserDefaultProps}
      />
      {unit ? (
        <span data-slot="stepper-unit" aria-hidden="true" className="text-muted-foreground flex shrink-0 items-center pe-double text-xs">
          {unit}
        </span>
      ) : null}
      </div>
      <button
        data-slot="stepper-plus"
        data-shared-border-cell=""
        aria-label={incrementLabel}
        type="button"
        onMouseDown={handleMouseDown(step)}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseLeave}
        onTouchStart={handleMouseDown(step)}
        onTouchEnd={handleMouseUp}
        disabled={!canStepUp}
        className="flex w-medium shrink-0 self-stretch cursor-pointer items-center justify-center hover:bg-muted disabled:opacity-50 disabled:cursor-not-allowed focus:outline-none focus-visible:bg-muted"
      >
        <AddIcon className="size-tiny" />
      </button>
    </div>
  );
  const stepperElement = (
    <>
      {stepperGroup}
      {refusal?.message ? (
        <span id={refusalId} role={announce ? "alert" : undefined} data-slot="stepper-refusal" className="text-destructive-foreground block w-full text-xs leading-tight">
          {refusal.message}
        </span>
      ) : null}
    </>
  );

  if (showLabel && id) {
    return (
      <Label id={id} labelElementId={labelElementId}>
        {stepperElement}
      </Label>
    );
  }

  return stepperElement;
};

// #endregion 🏬️Stepper
