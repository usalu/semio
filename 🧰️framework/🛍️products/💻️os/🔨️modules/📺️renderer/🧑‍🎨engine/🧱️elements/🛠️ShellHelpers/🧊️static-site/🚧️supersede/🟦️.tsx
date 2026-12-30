import { Button, Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogOverlay, DialogPortal, DialogTitle, useShellScopeOptional } from "@semio-tech/ui-react";
import { DocumentCloseDialog } from "../../../🏛️ShellHost/🚪️close-guard/🟦️.tsx";
import * as React from "../../../⚛️react-port/🟦️.ts";
import { localizedLabelTextV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { SUPERSEDE_LABELS_V1, type SupersedeGateV1 } from "./🟦️.ts";

/** 🚧️ Presents the shell's current replacement question in its own modal focus scope. */
export function SupersedeDialogV1({ gate, locale }: Readonly<{ gate: SupersedeGateV1; locale: string }>): React.ReactElement | null {
  const prompt = React.useSyncExternalStore(gate.subscribe, gate.current, gate.current);
  const scope = useShellScopeOptional();
  const cancel = React.useRef<HTMLButtonElement>(null);
  React.useEffect(() => () => gate.cancel(), [gate]);
  if (prompt === null) return null;
  const failureMessage = prompt.failed === null ? null : localizedLabelTextV1(SUPERSEDE_LABELS_V1[prompt.failed === "too-large" ? "tooLarge" : "failed"], locale);
  if (prompt.saveFile !== undefined) return <DocumentCloseDialog name={prompt.name ?? localizedLabelTextV1(SUPERSEDE_LABELS_V1.unnamed, locale)} locale={locale} failure={null} failureMessage={failureMessage} saving={prompt.saving === true} onKeep={() => prompt.answer("cancel")} onRetry={() => prompt.answer("save")} onSaveFile={prompt.saveFile} onDiscard={() => prompt.answer("continue")} />;
  const portal = scope?.portalLayerRef.current;
  if (scope && !portal) return null;
  const text = (key: keyof typeof SUPERSEDE_LABELS_V1) => localizedLabelTextV1(SUPERSEDE_LABELS_V1[key], locale);
  return (
    <Dialog open isolationRoot={scope?.rootRef.current ?? null} onOpenChange={open => { if (!open) prompt.answer("cancel"); }}>
      <DialogPortal container={portal}>
        <DialogOverlay />
        <DialogContent role="alertdialog" showCloseButton={false} onOpenAutoFocus={event => {
          if (cancel.current !== null) { event.preventDefault(); cancel.current.focus(); }
        }}>
          <DialogHeader>
            <DialogTitle>{text("title")}</DialogTitle>
            <DialogDescription>{text("body").replace("{name}", prompt.name ?? text("unnamed"))}</DialogDescription>
            {failureMessage === null ? null : <p role="alert">{failureMessage}</p>}
          </DialogHeader>
          <DialogFooter>
            <Button ref={cancel} type="button" icon="x" variant="ghost" text={text("cancel")} onClick={() => prompt.answer("cancel")} />
            <Button type="button" icon="arrow-right" variant="ghost" text={text("discard")} onClick={() => prompt.answer("continue")} />
            <Button type="button" icon="save" text={text("save")} onClick={() => prompt.answer("save")} />
          </DialogFooter>
        </DialogContent>
      </DialogPortal>
    </Dialog>
  );
}
