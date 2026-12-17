import { Surface, SharedBorderRow, useSharedBorderFrameRef } from "@semio-tech/ui-react";
import * as React from "../../../⚛️react-port/🟦️.ts";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";

const labels = { title: { en: "Check In", de: "Einchecken" }, message: { en: "Checkpoint message", de: "Checkpoint-Nachricht" }, cancel: { en: "Cancel", de: "Abbrechen" } } as const;

/** 📝️ Names a checkpoint while its originating document remains current. */
export function NamedCheckInDialog(props: Readonly<{ locale: string; current(): boolean; submit(message: string): void; close(): void }>): React.ReactElement {
  const [message, setMessage] = React.useState("");
  const inputRef = React.useRef<HTMLInputElement>(null);
  const frameRef = useSharedBorderFrameRef<HTMLDivElement>();
  const titleId = React.useId();
  const text = (key: keyof typeof labels) => localizedLabelTextV1(labels[key], props.locale);
  React.useEffect(() => inputRef.current?.focus(), []);
  return <Surface overlay level="dialog" fill="glass" ref={frameRef} role="dialog" aria-modal="true" aria-labelledby={titleId} data-shared-border-frame="" data-shared-border-edges="top right bottom left" onKeyDown={event => { if (event.key === "Escape") props.close(); }} className="pointer-events-auto absolute left-1/2 top-1/3 z-50 -translate-x-1/2 text-sm">
    <form onSubmit={event => { event.preventDefault(); if (props.current()) props.submit(message.trim()); props.close(); }}>
      <div className="p-double"><p id={titleId} className="font-semibold">{text("title")}</p><label>{text("message")}<input ref={inputRef} value={message} onChange={event => setMessage(event.target.value)} /></label></div>
      <SharedBorderRow edges={["top"]}><button data-shared-border-cell="" className="min-h-medium flex-1 px-double py-single" type="button" onClick={props.close}>{text("cancel")}</button><button data-shared-border-cell="" className="min-h-medium flex-1 px-double py-single" type="submit">{text("title")}</button></SharedBorderRow>
    </form>
  </Surface>;
}
