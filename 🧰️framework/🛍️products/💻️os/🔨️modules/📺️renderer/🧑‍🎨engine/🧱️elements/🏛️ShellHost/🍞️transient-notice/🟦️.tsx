import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import * as React from "../../⚛️react-port/🟦️.ts";
import { cn, sharedBorderlessBoxProps, useSharedBorderFrameRef } from "@semio-tech/ui-react";
import { scheduleShellTransientNoticeDismissV1, TRANSIENT_NOTICE_TONE_CLASS } from "../🎚️shell-model/🟦️.tsx";
import type { Severity } from "@semio-tech/framework";

export type TransientNoticeViewV1 = Readonly<{ id: number; message: string; kind: Severity; code?: string | undefined; action?: Readonly<{ label: string; run(): void; available?(): boolean }> | undefined; details?: Readonly<{ label: string; items: readonly string[] }> | undefined; held?: boolean | undefined }>;

/** 🧾️ A program notice of several lines is a report: its first line names what it is about, every further line is one note.
 * The notice states their number and holds the list; a single line is no report. A last line `+n` stands for `n` notes the
 * program left out for size. */
export function shellReportNoticeV1(message: string, locale: string): Readonly<{ message: string; details: NonNullable<TransientNoticeViewV1["details"]> }> | null {
  const [title, ...items] = message.split("\n").filter((line) => line.trim() !== "");
  if (title === undefined || items.length === 0) return null;
  const left = /^\+(\d+)$/u.exec(items.at(-1)!);
  const count = left === null ? items.length : items.length - 1 + Number(left[1]);
  const shown = left === null ? items : [...items.slice(0, -1), localizedLabelTextV1({ en: `and ${left[1]} more`, de: `und ${left[1]} weitere` }, locale)];
  const counted = localizedLabelTextV1(count === 1 ? { en: "note", de: "Hinweis" } : { en: "notes", de: "Hinweise" }, locale);
  return { message: `${title}: ${count} ${counted}`, details: { label: localizedLabelTextV1({ en: "Show list", de: "Liste anzeigen" }, locale), items: shown } };
}

/** 🍞️ One transient notice: errors and warnings interrupt as assertive alerts, everything else is polite status, and the close button is named with its notice. A notice whose action is not available is withdrawn.
 * A remark without action or report that no work holds closes itself, but never while the pointer rests on it or focus is inside it (WCAG 2.2.1), and closing it returns focus to where it came from. */
export function TransientNotice(props: Readonly<{ notice: TransientNoticeViewV1; closeLabel: string; onClose(): void }>): React.ReactElement {
  return <TransientNoticeFrame key={props.notice.id} {...props} />;
}

function TransientNoticeFrame(props: Readonly<{ notice: TransientNoticeViewV1; closeLabel: string; onClose(): void }>): React.ReactElement | null {
  const frameRef = useSharedBorderFrameRef<HTMLDivElement>();
  const urgent = props.notice.kind !== "info";
  const [pointed, setPointed] = React.useState(false);
  const [focused, setFocused] = React.useState(false);
  const cameFrom = React.useRef<HTMLElement | null>(null);
  const onClose = React.useRef(props.onClose);
  onClose.current = props.onClose;
  const timed = props.notice.action === undefined && props.notice.details === undefined && !props.notice.held && !pointed && !focused;
  React.useEffect(() => {
    if (!timed) return undefined;
    const timer = scheduleShellTransientNoticeDismissV1(() => onClose.current(), props.notice.kind);
    return () => clearTimeout(timer);
  }, [timed, props.notice.kind]);
  const close = () => {
    if (focused && cameFrom.current?.isConnected) cameFrom.current.focus({ preventScroll: true });
    props.onClose();
  };
  if (props.notice.action?.available?.() === false) return null;
  return (
    <div
      ref={frameRef}
      data-shared-border-frame=""
      data-shared-border-edges="top right bottom left"
      role={urgent ? "alert" : "status"}
      aria-live={urgent ? "assertive" : "polite"}
      data-semio-transient-notice=""
      data-notice-code={props.notice.code}
      onPointerEnter={() => setPointed(true)}
      onPointerLeave={() => setPointed(false)}
      onFocus={(event) => {
        if (event.relatedTarget instanceof HTMLElement && !event.currentTarget.contains(event.relatedTarget)) cameFrom.current = event.relatedTarget;
        setFocused(true);
      }}
      onBlur={(event) => { if (!event.currentTarget.contains(event.relatedTarget)) setFocused(false); }}
      className={cn("pointer-events-auto absolute top-[calc(var(--navbar-band-height)+var(--spacing-single))] left-1/2 z-50 w-max max-w-[min(90vw,40rem)] -translate-x-1/2 break-words border px-double py-single text-sm", TRANSIENT_NOTICE_TONE_CLASS[props.notice.kind])}
    >
      {props.notice.message}
      {props.notice.action ? (
        <button {...sharedBorderlessBoxProps} type="button" data-semio-transient-notice-action="" className="pointer-events-auto ml-single font-medium underline" onClick={() => { close(); props.notice.action?.run(); }}>
          {props.notice.action.label}
        </button>
      ) : null}
      {props.notice.details ? (
        <details data-semio-transient-notice-details="" className="pointer-events-auto">
          <summary className="cursor-pointer font-medium underline">{props.notice.details.label}</summary>
          <ul tabIndex={0} aria-label={props.notice.details.label} className="max-h-[40vh] list-disc overflow-y-auto pl-double text-left">
            {props.notice.details.items.map((item, index) => (
              <li key={index}>{item}</li>
            ))}
          </ul>
        </details>
      ) : null}
      <button {...sharedBorderlessBoxProps} type="button" className="pointer-events-auto ml-single underline" aria-label={`${props.closeLabel}: ${props.notice.message}`} onClick={close}>
        {props.closeLabel}
      </button>
    </div>
  );
}
