import { Button, glassClass, SharedBorderRow, SurfaceScope, useSharedBorderFrameRef } from "@semio-tech/ui-react";
import { useId, useLayoutEffect, useRef, useState } from "../../../⚛️react-port/🟦️.ts";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";

const labels = {
  title: { en: "Check In", de: "Einchecken" },
  message: { en: "Checkpoint message", de: "Checkpoint-Nachricht" },
  cancel: { en: "Cancel", de: "Abbrechen" },
} as const;

/** 🏷️ Labels the shell's checkpoint command and its confirmation dialog. */
export function namedCheckInLabel(locale: string): string {
  return localizedLabelTextV1(labels.title, locale);
}

/** 📝️ Names a checkpoint while its originating document remains current. */
export function NamedCheckInDialog(props: Readonly<{ locale: string; current(): boolean; submit(message: string): void; close(): void }>) {
  const [message, setMessage] = useState("");
  const inputRef = useRef<HTMLInputElement>(null);
  const dialogRef = useRef<HTMLDialogElement>(null);
  const frameRef = useSharedBorderFrameRef(dialogRef);
  const titleId = useId();
  const title = namedCheckInLabel(props.locale);

  useLayoutEffect(() => {
    const trigger = document.activeElement;
    const dialog = dialogRef.current;
    if (!dialog) return;
    dialog.showModal();
    inputRef.current?.focus();
    return () => {
      if (dialog.open) dialog.close();
      if (trigger instanceof HTMLElement && trigger.isConnected) trigger.focus();
    };
  }, []);

  return <SurfaceScope level="dialog" fill="glass">
    <dialog
      ref={frameRef}
      aria-labelledby={titleId}
      data-shared-border-frame=""
      data-shared-border-edges="top right bottom left"
      data-level="dialog"
      className={"max-h-[90vh] w-[min(30rem,90vw)] overflow-visible p-0 text-foreground " + glassClass}
      onCancel={event => { event.preventDefault(); props.close(); }}
    >
      <form className="flex max-h-[90vh] flex-col" onSubmit={event => {
        event.preventDefault();
        if (props.current()) props.submit(message.trim());
        props.close();
      }}>
        <div className="min-h-0 overflow-auto p-double">
          <h2 id={titleId} className="font-semibold">{title}</h2>
          <label className="flex flex-col">
            {localizedLabelTextV1(labels.message, props.locale)}
            <input ref={inputRef} value={message} onChange={event => setMessage(event.target.value)} />
          </label>
        </div>
        <SharedBorderRow edges={["top"]}>
          <Button icon="x" type="button" variant="outline" onClick={props.close}>{localizedLabelTextV1(labels.cancel, props.locale)}</Button>
          <Button icon="check" type="submit" variant="outline">{title}</Button>
        </SharedBorderRow>
      </form>
    </dialog>
  </SurfaceScope>;
}
