import * as React from "../../../⚛️react-port/🟦️.ts";
import { type ActionArgDef } from "@semio-tech/framework";
import { UIDialog, type UIDialogProps } from "@semio-tech/ui-react";
import { type ShellDialogV1, type ShellDialogOriginV1 } from "../🟦️.ts";

export type OwnedShellDialogProps<Arg extends ActionArgDef = ActionArgDef> = Readonly<{
  owner: ShellDialogV1;
  active?: boolean;
  dialog: UIDialogProps<Arg>["dialog"];
  renderField: UIDialogProps<Arg>["renderField"];
  notice?: UIDialogProps<Arg>["notice"];
  choiceRevisions?: UIDialogProps<Arg>["choiceRevisions"];
  isCurrent: (origin: ShellDialogOriginV1) => boolean;
  close: (openingId: number) => boolean;
  dispatch: (actionId: string, origin: ShellDialogOriginV1, args?: Record<string, unknown>) => void;
}>;

/** 📨️ A new opening remounts staged fields; late callbacks can only consume their exact opening. A choice
 * dispatches its own action with its dispatch args (`dialogChoiceArgs`: the seed context, the args it requires
 * and its id), the submit its action with the merged args, and any dismissal the cancel action. */
export function OwnedShellDialog<Arg extends ActionArgDef>({ owner, active = true, dialog, renderField, notice, choiceRevisions, isCurrent, close, dispatch }: OwnedShellDialogProps<Arg>): React.ReactElement | null {
  if (!isCurrent(owner.origin)) return null;
  const settle = (actionId: string | undefined, args?: Record<string, unknown>): void => {
    const current = isCurrent(owner.origin);
    if (!close(owner.openingId) || !current || actionId === undefined) return;
    dispatch(actionId, owner.origin, args);
  };
  return <UIDialog<Arg> key={owner.openingId} dialog={dialog} active={active} seedArgs={owner.seedArgs} renderField={renderField} notice={notice} choiceRevisions={choiceRevisions}
    onSubmit={(args) => settle(dialog.submitAction, args)} onChoose={(choice, args) => settle(choice.action, args)} onCancel={() => settle(dialog.cancelAction)} />;
}
