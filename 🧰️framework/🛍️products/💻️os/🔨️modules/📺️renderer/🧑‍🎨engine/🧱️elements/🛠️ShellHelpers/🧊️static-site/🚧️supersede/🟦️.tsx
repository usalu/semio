/** 🚧️ The question of the supersede gate. @see ./🟦️.ts */
import { Dialog, DialogContent, registerEscapeKeeperV1, SharedBorderRow } from "@semio-tech/ui-react";
import * as React from "../../../⚛️react-port/🟦️.ts";
import { localizedLabelTextV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { SUPERSEDE_LABELS_V1, type SupersedeGateV1, type SupersedePromptV1 } from "./🟦️.ts";

/** 🗣️ One label of the question in `locale`, `{name}` filled. */
export function supersedeTextV1(key: keyof typeof SUPERSEDE_LABELS_V1, locale: string, name = ""): string {
  return localizedLabelTextV1(SUPERSEDE_LABELS_V1[key], locale).replaceAll("{name}", () => name);
}

/** 🚪️ Focus starts on Cancel and returns to where it was; Escape keeps everything as it is, ahead of every other surface that closes on it. */
function Question({ prompt, locale }: Readonly<{ prompt: SupersedePromptV1; locale: string }>): React.ReactElement {
  const uid = React.useId();
  const cancel = React.useRef<HTMLButtonElement>(null);
  React.useLayoutEffect(() => { cancel.current?.focus(); }, [prompt]);
  React.useEffect(() => registerEscapeKeeperV1(() => true), []);
  const button = (label: "save" | "discard" | "cancel", choice: "save" | "continue" | "cancel") => (
    <button ref={choice === "cancel" ? cancel : undefined} data-shared-border-cell="" data-semio-supersede-choice={choice} className="min-h-medium min-w-0 flex-1 px-double py-single pointer-coarse:min-h-11 [overflow-wrap:anywhere]" type="button" onClick={() => prompt.answer(choice)}>{supersedeTextV1(label, locale)}</button>
  );
  return (
    <Dialog open onOpenChange={(open) => { if (!open) prompt.answer("cancel"); }}>
    <DialogContent role="alertdialog" aria-modal="true" aria-labelledby={`${uid}-title`} aria-describedby={`${uid}-body`} data-semio-supersede="" showCloseButton={false} onOpenAutoFocus={event => { event.preventDefault(); cancel.current?.focus(); }} onPointerDownOutside={(event) => event.preventDefault()} className="text-sm">
      <SharedBorderRow orientation="vertical" framed={false} scrollable>
        <div data-shared-border-cell="" className="p-double">
          <p id={`${uid}-title`} className="font-semibold">{supersedeTextV1("title", locale)}</p>
          <p id={`${uid}-body`}>{supersedeTextV1("body", locale, prompt.name ?? supersedeTextV1("unnamed", locale))}</p>
          {prompt.failed === null ? null : <p role="alert">{supersedeTextV1(prompt.failed === "too-large" ? "tooLarge" : "failed", locale)}</p>}
        </div>
        <SharedBorderRow data-shared-border-cell="" framed={false} wrap>
          {button("save", "save")}
          {button("discard", "continue")}
          {button("cancel", "cancel")}
        </SharedBorderRow>
      </SharedBorderRow>
    </DialogContent>
    </Dialog>
  );
}

export function SupersedeDialogV1({ gate, locale }: Readonly<{ gate: SupersedeGateV1; locale: string }>): React.ReactElement | null {
  const prompt = React.useSyncExternalStore(gate.subscribe, gate.current, gate.current);
  return prompt === null ? null : <Question prompt={prompt} locale={locale} />;
}
