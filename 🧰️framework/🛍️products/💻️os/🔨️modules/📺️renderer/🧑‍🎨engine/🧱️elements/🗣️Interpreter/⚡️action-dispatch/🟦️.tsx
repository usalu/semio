/** ⚡️ How a retained view dispatches a trigger: the control icon node, the trigger dispatch, the continuous trigger lane and the wire value conversion.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; importers import this module directly.
 */

import { useLayoutEffect, useMemo, type ReactElement } from "../../⚛️react-port/🟦️.ts";
import { Icon, type IconName } from "@semio-tech/ui-react";
import { type ContinuousGestureLane, continuousPressIdentity, createContinuousGestureLane } from "@semio-tech/framework";
import { emitIntent } from "../../📃️UiDocumentStore/🟦️.tsx";
import { type UiNodeRecord, type UiTrigger, type UiValue } from "@semio-tech/framework";
import { type UiInterpreterContext } from "../🧷️interpreter-context/🟦️.ts";
import { dispatchControlTrigger, type UiControlContext } from "../🎛️control-port/🟦️.ts";

//#region 🔖️UiInterpreter
//#region ActionDispatch
export function resolveControlIconNode(iconId: string, size: number | "tiny" | "small" | "base" | "large" = "small"): ReactElement {
  return <Icon icon={iconId as IconName} size={size} />;
}

export function dispatchTrigger(context: UiInterpreterContext, record: UiNodeRecord, trigger: UiTrigger, input?: UiValue): ReturnType<UiInterpreterContext["onIntent"]> {
  const intent = emitIntent(context.store, record, trigger, input);
  return intent ? context.onIntent(intent) : undefined;
}

//#region 🎚️ContinuousControlLane
type GestureInput<Value> =
  | { value: Value; gesture: string; commit: boolean }
  | { gesture: string; abort: Parameters<ContinuousGestureLane<Value>["abort"]>[0] };

/** 🎚️ Repaints update the callback. A new owner gets a fresh lane, so pending releases retain their original destination. */
export function useControlGestureLane<Value>(owner: object | undefined, key: string, scope: string, dispatch: (input: GestureInput<Value>) => void | Promise<void>): ContinuousGestureLane<Value> {
  const binding = useMemo(() => {
    let gesture: string | null = null;
    const target = { dispatch };
    const lane = createContinuousGestureLane<Value>({
      send(value, phase) {
        const id = gesture ?? continuousPressIdentity(key);
        gesture = phase === "commit" ? null : id;
        return target.dispatch({ value, gesture: id, commit: phase === "commit" });
      },
      abort(reason) {
        if (gesture === null) return;
        const id = gesture;
        gesture = null;
        return target.dispatch({ gesture: id, abort: reason });
      },
    });
    return { target, lane };
  }, [owner, key, scope]);
  useLayoutEffect(() => { binding.target.dispatch = dispatch; });
  useLayoutEffect(() => () => binding.lane.abort("retired"), [binding]);
  return binding.lane;
}

/** 🪪️ A retained control belongs to its source, document, row and bound target throughout a press. */
export function useContinuousTriggerLane(context: UiControlContext, record: UiNodeRecord): ContinuousGestureLane<UiValue> {
  const component = record.component;
  const target = component.type === "input" ? component.draftTarget : undefined;
  const scope = JSON.stringify([context.localDocumentOwner?.id, context.domScope, context.controls.surface(), record.key, component.type, target ?? record.bindings]);
  return useControlGestureLane<UiValue>(context.controls.identity, record.key, scope, input =>
    dispatchControlTrigger(context, record, "change", input as UiValue)?.then(() => undefined));
}
//#endregion 🎚️ContinuousControlLane

/** 🧬️ Widens a primitive into the untagged `UiValue` union — every `Change`/`Delta` trigger's own
 * payload is always one of these three JS-native shapes, never a nested list/map, at this call site. */
export function toUiValue(value: string | number | boolean): UiValue {
  return value as UiValue;
}
//#endregion ActionDispatch
//#endregion 🔖️UiInterpreter
