import { UI_DECIMAL_QUAD_COMMIT, uiDecimalQuad, uiInputCommitsOnBlur, uiNumberInputTransport, uiTextWithinMaxLength } from "@semio-tech/ui-contract/component";
/** 🎛️ The declarative control boundary: control types, their disabled and activity rules, action dispatch and the slider and stepper controls.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; importers import this module directly.
 */

import { type ReactElement } from "../../⚛️react-port/🟦️.ts";
import {
  Button,
  ColourPicker,
  SharedBorderRow,
  IconSelector,
  Input,
  Ring,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  Slider,
  Stepper,
  Textarea,
  Toggle,
  classifyIconSelectorMode,
  loadingBorderElementClass,
  waitingBorderElementClass
} from "@semio-tech/ui-react";
import { type ActionDescriptor } from "@semio-tech/framework";
import { uiAccessibilityValueV1 } from "@semio-tech/ui-contract/presentation/accessibility";
import { interpLabel } from "../🧷️interpreter-context/🟦️.ts";
import { useLocalDocumentOwnerV1, useLocalDocumentWindowV1 } from "../🧭️local-document-owner/🟦️.ts";
import { resolveControlIconNode, useControlGestureLane } from "../⚡️action-dispatch/🟦️.tsx";
import { FileAnswerField } from "../📎️file-answer/🟦️.tsx";

//#region 🔖️UiInterpreter
//#region DeclarativeControlBoundary
type DeclarativeControlBase = {
  readonly id?: string;
  readonly disabled?: boolean;
  readonly loading?: boolean;
  readonly waiting?: boolean;
  readonly presence?: { readonly state?: string; readonly status?: string };
};

type DeclarativeUiControl =
  | (DeclarativeControlBase & { readonly type: "input"; readonly id: string; readonly inputKind: string; readonly value: string; readonly placeholder?: string; readonly commit?: string; readonly min?: number; readonly max?: number; readonly step?: number; readonly accept?: string; readonly maxLength?: number; readonly maxBytes?: number; readonly onChange: ActionDescriptor })
  | (DeclarativeControlBase & { readonly type: "select"; readonly id: string; readonly value: string; readonly items: readonly { readonly value: string; readonly label: string }[]; readonly placeholder?: string; readonly onChange: ActionDescriptor })
  | (DeclarativeControlBase & { readonly type: "toggle"; readonly id: string; readonly iconId: string; readonly pressed: boolean; readonly text?: string; readonly onChange: ActionDescriptor })
  | (DeclarativeControlBase & { readonly type: "keyValue"; readonly entries: readonly { readonly label: string; readonly value: string }[] })
  | (DeclarativeControlBase & { readonly type: "slider"; readonly id: string; readonly value: number; readonly min: number; readonly max: number; readonly step: number; readonly unit?: string; readonly snaps?: readonly number[]; readonly onChange: ActionDescriptor })
  | (DeclarativeControlBase & { readonly type: "numberStepper"; readonly id: string; readonly value: number; readonly step: number; readonly uniform: boolean; readonly min?: number; readonly max?: number; readonly onAbsolute: ActionDescriptor; readonly onDelta: ActionDescriptor })
  | (DeclarativeControlBase & { readonly type: "ring"; readonly id: string; readonly orbId: string; readonly t: number; readonly onChange: ActionDescriptor })
  | (DeclarativeControlBase & { readonly type: "iconSelect"; readonly id: string; readonly value: string; readonly uniform: boolean; readonly classifierKind: string; readonly onChange: ActionDescriptor })
  | (DeclarativeControlBase & { readonly type: "button"; readonly iconId: string; readonly label: string; readonly action: ActionDescriptor });

function declarativeControlDisabled(control: DeclarativeControlBase): boolean {
  return control.disabled === true || control.presence?.state === "disabled";
}

function declarativeControlActivityClass(control: DeclarativeControlBase): string | undefined {
  if (control.loading || control.presence?.status === "loading") return loadingBorderElementClass;
  if (control.waiting || control.presence?.status === "waiting") return waitingBorderElementClass;
  return undefined;
}

function dispatchDeclarativeControlAction(onAction: (action: ActionDescriptor) => void, descriptor: ActionDescriptor, patch: Record<string, unknown>): void {
  return onAction({ ...descriptor, args: { ...(typeof descriptor.args === "object" && descriptor.args != null ? descriptor.args : {}), ...patch } });
}

/** 🎛️ Renders the owned structural control payload retained by panel-tree composition. */
export function renderUiControl(control: DeclarativeUiControl, onAction: (action: ActionDescriptor) => void, path?: string): ReactElement {
  switch (control.type) {
    case "input": {
      const commitOnBlur = uiInputCommitsOnBlur(control.commit);
      const commitValue = (raw: string) => {
        const value = control.commit === UI_DECIMAL_QUAD_COMMIT ? uiDecimalQuad(raw) : control.inputKind === "number" ? uiNumberInputTransport(raw, Number(raw), control.commit) : raw;
        if (value !== undefined) dispatchDeclarativeControlAction(onAction, control.onChange, { value });
      };
      if (control.inputKind === "longText") {
        return <Textarea id={control.id} disabled={declarativeControlDisabled(control)} data-ui-path={path} className="min-h-[4.5rem] w-full min-w-0" value={control.value} placeholder={control.placeholder} onChange={commitOnBlur ? undefined : (event) => commitValue(uiTextWithinMaxLength(event.target.value, control.maxLength))} onBlur={commitOnBlur ? (event) => commitValue(uiTextWithinMaxLength(event.target.value, control.maxLength)) : undefined} />;
      }
      if (control.inputKind === "file") {
        return <FileAnswerField id={control.id} value={control.value} accept={control.accept} maxBytes={control.maxBytes} disabled={declarativeControlDisabled(control)} send={async (args) => { dispatchDeclarativeControlAction(onAction, control.onChange, args); return true; }} />;
      }
      if (control.inputKind === "color") return <DeclarativeColourControl control={control} onAction={onAction} path={path} />;
      const inputType = control.inputKind === "dateTime" ? "datetime-local" : ["number", "date", "email", "url", "tel", "time"].includes(control.inputKind) ? control.inputKind : "text";
      return <Input id={control.id} disabled={declarativeControlDisabled(control)} data-ui-path={path} type={inputType} className="h-medium w-full min-w-0" value={control.value} placeholder={control.placeholder} min={control.min} max={control.max} step={control.step} onChange={commitOnBlur ? undefined : (event) => commitValue(uiTextWithinMaxLength(event.target.value, control.maxLength))} onBlur={commitOnBlur ? (event) => commitValue(uiTextWithinMaxLength(event.target.value, control.maxLength)) : undefined} />;
    }
    case "select":
      return (
        <Select id={control.id} disabled={declarativeControlDisabled(control)} value={control.value || undefined} onValueChange={(value) => dispatchDeclarativeControlAction(onAction, control.onChange, { value })}>
          <SelectTrigger id={control.id} data-ui-path={path} className="h-medium w-full min-w-0" size="sm"><SelectValue placeholder={control.placeholder ?? interpLabel("ui.common.select")} /></SelectTrigger>
          <SelectContent>{control.items.map((item, index) => <SelectItem key={`${control.id}:${index}:${item.value}`} value={item.value}>{item.label}</SelectItem>)}</SelectContent>
        </Select>
      );
    case "toggle":
      return <Toggle id={control.id} disabled={declarativeControlDisabled(control)} pressed={control.pressed} text={control.text} icon={resolveControlIconNode(control.iconId)} onPressedChange={(pressed) => dispatchDeclarativeControlAction(onAction, control.onChange, { pressed })} />;
    case "keyValue":
      return <dl className="grid grid-cols-[auto_1fr] gap-x-single gap-y-single text-xs" data-ui-path={path}>{control.entries.map((entry, index) => <div key={`${entry.label}:${index}`} className="contents"><dt className="text-muted-foreground">{entry.label}</dt><dd className="tabular-nums">{entry.value}</dd></div>)}</dl>;
    case "slider":
      return <DeclarativeSliderControl control={control} onAction={onAction} path={path} />;
    case "numberStepper":
      return <DeclarativeStepperControl control={control} onAction={onAction} />;
    case "ring":
      return <DeclarativeRingControl control={control} onAction={onAction} />;
    case "iconSelect":
      return <IconSelector disabled={declarativeControlDisabled(control)} classifyIconSelectorMode={control.classifierKind === "puzzle2d" ? classifyIconSelectorMode : undefined} id={control.id} onChange={(next) => dispatchDeclarativeControlAction(onAction, control.onChange, { value: next })} uniform={control.uniform} value={control.value} />;
    case "button": {
      const activityClass = declarativeControlActivityClass(control);
      return <Button id={control.id} data-ui-path={path} text={control.label} icon={resolveControlIconNode(control.iconId)} disabled={declarativeControlDisabled(control)} onClick={() => onAction(control.action)} className={activityClass} aria-busy={Boolean(activityClass) || undefined} />;
    }
  }
}
function useDeclarativeLane<Value = number>(onAction: (action: ActionDescriptor) => void, descriptor: ActionDescriptor, key: string) {
  const owner = useLocalDocumentOwnerV1();
  const window = useLocalDocumentWindowV1();
  return useControlGestureLane<Value>(owner ?? undefined, key, JSON.stringify([window, descriptor]), input =>
    dispatchDeclarativeControlAction(onAction, descriptor, input));
}

function DeclarativeColourControl({ control, onAction, path }: { readonly control: Extract<DeclarativeUiControl, { type: "input" }>; readonly onAction: (action: ActionDescriptor) => void; readonly path?: string }) {
  const lane = useDeclarativeLane<string>(onAction, control.onChange, control.id);
  const discrete = uiInputCommitsOnBlur(control.commit);
  return (
    <SharedBorderRow data-ui-path={path} className="w-full">
      <ColourPicker id={control.id} sharedBorderCell value={control.value} disabled={declarativeControlDisabled(control)}
        label={control.placeholder || interpLabel("ui.host.colourText")}
        onPreview={discrete ? undefined : lane.offer} onCancel={lane.abort}
        onPick={value => {
          if (discrete) return dispatchDeclarativeControlAction(onAction, control.onChange, { value });
          if (!lane.open()) lane.offer(value);
          lane.commit(value);
        }} />
    </SharedBorderRow>
  );
}

function DeclarativeRingControl({ control, onAction }: { readonly control: Extract<DeclarativeUiControl, { type: "ring" }>; readonly onAction: (action: ActionDescriptor) => void }) {
  const owner = useLocalDocumentOwnerV1();
  const window = useLocalDocumentWindowV1();
  const lane = useControlGestureLane<number>(owner ?? undefined, control.id, JSON.stringify([window, control.orbId, control.onChange]), input =>
    dispatchDeclarativeControlAction(onAction, control.onChange, "value" in input ? { t: input.value, gesture: input.gesture, commit: input.commit } : input));
  return (
    <Ring id={control.id} onOrbChange={(_id, _old, value) => lane.offer(value)}
      onOrbCommit={() => lane.commit()} onOrbCancel={() => lane.abort("captureLost")}
      orbs={[{ disabled: declarativeControlDisabled(control), id: control.orbId, selected: true, t: control.t }]} />
  );
}

function DeclarativeSliderControl({ control, onAction, path }: { readonly control: Extract<DeclarativeUiControl, { type: "slider" }>; readonly onAction: (action: ActionDescriptor) => void; readonly path?: string }) {
  const lane = useDeclarativeLane(onAction, control.onChange, control.id);
  const scalar = (values: readonly number[]) => values[0] ?? control.value;
  return (
    <Slider
      unit={control.unit}
      id={control.id}
      data-ui-path={path}
      disabled={declarativeControlDisabled(control)}
      className="w-full min-w-0"
      max={control.max}
      min={control.min}
      step={control.step}
      snapValues={control.snaps}
      value={[control.value]}
      aria-valuetext={uiAccessibilityValueV1({ type: "slider", value: control.value, min: control.min, max: control.max, step: control.step, unit: control.unit ?? null, snaps: [...(control.snaps ?? [])] }).valueText ?? undefined}
      onValueChange={(values) => lane.offer(values[0] ?? control.value)}
      onValueCommit={(values) => lane.commit(scalar(values))}
      onValueTypedCommit={(values) => lane.commitExact(scalar(values))}
      onPointerCancel={() => lane.abort("captureLost")}
      onBlur={() => lane.abort("blur")}
    />
  );
}

function DeclarativeStepperControl({ control, onAction }: { readonly control: Extract<DeclarativeUiControl, { type: "numberStepper" }>; readonly onAction: (action: ActionDescriptor) => void }) {
  const lane = useDeclarativeLane(onAction, control.onAbsolute, control.id);
  return <Stepper id={control.id} disabled={declarativeControlDisabled(control)} step={control.step} min={control.min} max={control.max} value={control.uniform ? control.value : undefined} mixed={!control.uniform} onChange={(value) => lane.offer(value)} onPointerUp={() => lane.commit()} onPointerCancel={() => lane.commit()} onEditCancel={() => lane.abort("blur")} onDelta={(delta) => dispatchDeclarativeControlAction(onAction, control.onDelta, { delta })} />;
}
//#endregion DeclarativeControlBoundary
//#endregion 🔖️UiInterpreter
