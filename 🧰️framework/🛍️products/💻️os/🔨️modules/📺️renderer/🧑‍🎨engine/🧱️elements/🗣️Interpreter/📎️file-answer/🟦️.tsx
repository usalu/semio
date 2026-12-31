/** 📎️ The file field: the native picker, its visible bound, progress with cancel, the refusal of an oversized file, and the
 * chosen file with its removal.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; {@link ../✍️input-views/🟦️.tsx} renders every `file` input with it.
 */
import { useEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { Button, Input, useLabelFormatter, useUiTranslation } from "@semio-tech/ui-react";
import { resolveControlIconNode } from "../⚡️action-dispatch/🟦️.tsx";
import { byteExtentTextV1 } from "../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { FILE_ANSWER_CLEAR_V1, fileAnswerMaximumBytesV1, sendFileAnswerV1, type FileAnswerArgumentsV1, type FileAnswerOutcomeV1 } from "./🟦️.ts";

type Phase = Readonly<{ kind: "idle" }> | Readonly<{ kind: "sending"; name: string; completed: number; total: number; cancelling?: boolean }> | Readonly<{ kind: FileAnswerOutcomeV1; name: string; size: number }>;

export interface FileAnswerFieldProps {
  readonly id: string;
  readonly value: string;
  readonly accept?: string | null;
  readonly maxBytes?: number | null;
  readonly disabled: boolean;
  readonly label?: string;
  readonly labelledBy?: string;
  readonly describedBy?: string;
  readonly errorId?: string;
  readonly required?: boolean;
  readonly invalid?: boolean;
  readonly dataUiNodeId?: number;
  readonly dataUiNodeKey?: string;
  send(args: FileAnswerArgumentsV1): Promise<boolean>;
}

export function FileAnswerField(props: FileAnswerFieldProps) {
  const [phase, setPhase] = useState<Phase>({ kind: "idle" });
  const running = useRef<AbortController | null>(null);
  const send = useRef(props.send);
  send.current = props.send;
  useEffect(() => () => running.current?.abort(), []);
  const { i18n } = useUiTranslation();
  const limitLabel = useLabelFormatter("ui.host.fileLimit");
  const tooLargeLabel = useLabelFormatter("ui.host.fileTooLarge");
  const progressLabel = useLabelFormatter("ui.host.fileProgress");
  const addedLabel = useLabelFormatter("ui.host.fileAdded");
  const failedLabel = useLabelFormatter("ui.host.fileFailed");
  const cancelledLabel = useLabelFormatter("ui.host.fileCancelled");
  const cancellingLabel = useLabelFormatter("ui.host.fileCancelling");
  const removeLabel = useLabelFormatter("ui.host.fileRemove");
  const cancelLabel = useLabelFormatter("ui.host.fileCancel");
  const maximumBytes = fileAnswerMaximumBytesV1(props.maxBytes);
  const limit = byteExtentTextV1(maximumBytes, i18n.language);
  const busy = phase.kind === "sending";
  const refused = phase.kind === "tooLarge" || phase.kind === "failed";
  const refusal = phase.kind === "tooLarge" ? tooLargeLabel({ name: phase.name, size: byteExtentTextV1(phase.size, i18n.language, "ceil"), limit }) : phase.kind === "failed" ? failedLabel({ name: phase.name }) : null;
  const told = phase.kind === "sending" && phase.cancelling ? cancellingLabel({ name: phase.name }) : phase.kind === "added" ? addedLabel({ name: phase.name }) : phase.kind === "cancelled" ? cancelledLabel({ name: phase.name }) : "";
  const start = async (file: File) => {
    running.current?.abort();
    const controller = new AbortController();
    running.current = controller;
    const owns = () => running.current === controller;
    setPhase({ kind: "sending", name: file.name, completed: 0, total: file.size });
    const outcome = await sendFileAnswerV1(file, {
      maximumBytes,
      signal: controller.signal,
      send: (args) => send.current(args),
      progress: (completed, total) => { if (owns() && !controller.signal.aborted) setPhase({ kind: "sending", name: file.name, completed, total }); }
    });
    if (owns()) { running.current = null; setPhase({ kind: outcome, name: file.name, size: file.size }); }
  };
  const hintId = `${props.id}-limit`;
  const refusalId = `${props.id}-refusal`;
  return (
    <span className="flex w-full min-w-0 flex-col gap-single" aria-busy={busy || undefined}>
      <Input
        id={props.id}
        data-ui-node-id={props.dataUiNodeId}
        data-ui-node-key={props.dataUiNodeKey}
        type="file"
        aria-label={props.label}
        aria-labelledby={props.labelledBy}
        aria-required={props.required || undefined}
        aria-invalid={props.invalid || refused || undefined}
        aria-errormessage={props.invalid ? props.errorId : refused ? refusalId : undefined}
        aria-describedby={[props.describedBy, hintId, refused ? refusalId : undefined].filter(Boolean).join(" ")}
        disabled={props.disabled || busy}
        accept={props.accept ?? undefined}
        className="h-[var(--tree-inline-control-height,var(--size-medium))] w-full min-w-0"
        onChange={(event) => {
          const file = event.target.files?.[0];
          event.target.value = "";
          if (file) void start(file);
        }}
      />
      <span id={hintId} className="text-muted-foreground text-xs">{limitLabel({ limit })}</span>
      {phase.kind === "sending" ? (
        <span className="flex w-full min-w-0 items-center gap-single">
          <progress className="min-w-0 flex-1" max={Math.max(1, phase.total)} value={phase.completed} aria-label={progressLabel({ name: phase.name })} />
          <Button id={`${props.id}-cancel`} icon={resolveControlIconNode("x")} text={cancelLabel()} aria-disabled={phase.cancelling || undefined} onClick={() => { if (!phase.cancelling) { running.current?.abort(); setPhase({ ...phase, cancelling: true }); } }} />
        </span>
      ) : props.value ? (
        <span className="flex w-full min-w-0 items-center gap-single">
          <span className="min-w-0 flex-1 truncate">{props.value}</span>
          <Button id={`${props.id}-remove`} icon={resolveControlIconNode("trash-2")} aria-label={removeLabel({ name: props.value })} title={removeLabel({ name: props.value })} disabled={props.disabled} onClick={() => { setPhase({ kind: "idle" }); void send.current(FILE_ANSWER_CLEAR_V1); }} />
        </span>
      ) : null}
      {refusal ? <span id={refusalId} role="alert" data-slot="input-refusal" className="text-destructive text-xs leading-tight">{refusal}</span> : null}
      <span role="status" aria-live="polite" className="text-xs">{told}</span>
    </span>
  );
}
