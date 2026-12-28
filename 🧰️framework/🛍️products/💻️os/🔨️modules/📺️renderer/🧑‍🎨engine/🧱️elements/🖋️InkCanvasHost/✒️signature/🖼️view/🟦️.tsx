/** 🖼️ The ink signature control of an `ink-canvas` scene in `signature` view mode: immediate local ink, one committed value per stroke, undo, clear, the typed-name alternative and the read-only preview. */
import { Button, Input, SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react";
import { splitUiTextChunks } from "@semio-tech/ui-contract/component";
import type { ComponentSceneHostProps } from "@semio-tech/framework";
import * as React from "../../../⚛️react-port/🟦️.ts";
import { appendInkStroke, INK_SIGNATURE_LIMITS, inkStrokePath, normalizeInkStroke, parseInkSignature, typedInkSignature, undoInkStroke, type InkSignatureValue } from "../🟦️.ts";

const TEXTS = {
  en: { unsigned: "Not signed", signed: (count: number) => `Signed, ${count} ${count === 1 ? "stroke" : "strokes"}`, undo: "Undo last stroke", clear: "Clear signature", name: "Type your name to sign", use: "Use typed name", full: "The signature is full. Undo a stroke or clear it.", reduced: "This signature is too detailed to edit here. Clear it to sign again.", undrawable: (letters: string) => `These characters cannot be drawn: ${letters}` },
  de: { unsigned: "Nicht unterschrieben", signed: (count: number) => `Unterschrieben, ${count} ${count === 1 ? "Strich" : "Striche"}`, undo: "Letzten Strich rückgängig machen", clear: "Unterschrift löschen", name: "Zum Unterschreiben Namen eintippen", use: "Getippten Namen übernehmen", full: "Die Unterschrift ist voll. Machen Sie einen Strich rückgängig oder löschen Sie sie.", reduced: "Diese Unterschrift ist zu detailliert, um sie hier zu bearbeiten. Löschen Sie sie, um neu zu unterschreiben.", undrawable: (letters: string) => `Diese Zeichen können nicht gezeichnet werden: ${letters}` },
} as const;

const key = (value: InkSignatureValue | null) => JSON.stringify(value);

type Contact = { readonly pointerId: number; readonly samples: [number, number][] };

export function InkSignatureView({ documentJson, onAction }: { readonly documentJson: string; readonly onAction: ComponentSceneHostProps["onAction"] }) {
  const inputId = React.useId();
  const document = React.useMemo(() => parseInkSignature(documentJson), [documentJson]);
  const published = key(document?.value ?? null);
  const [sent, setSent] = React.useState<readonly (InkSignatureValue | null)[]>([]);
  const [seen, setSeen] = React.useState(published);
  const [live, setLive] = React.useState<readonly number[] | null>(null);
  const [notice, setNotice] = React.useState<string | null>(null);
  const [name, setName] = React.useState("");
  const contact = React.useRef<Contact | null>(null);
  const current = React.useRef<InkSignatureValue | null>(null);
  if (seen !== published) {
    const echoed = sent.findIndex((value) => key(value) === published);
    setSeen(published);
    setSent(echoed < 0 ? [] : sent.slice(echoed + 1));
    setNotice(null);
  }
  const value = sent.length ? sent[sent.length - 1]! : (document?.value ?? null);
  current.current = value;
  if (!document) return null;
  const text = TEXTS[document.locale], commit = document.commit;
  const width = value?.width ?? INK_SIGNATURE_LIMITS.width, height = value?.height ?? INK_SIGNATURE_LIMITS.height;
  const strokes = value?.strokes ?? [];
  const status = strokes.length ? text.signed(strokes.length) : text.unsigned;
  const drawable = commit !== undefined && !document.disabled && !(document.reduced && value !== null);

  const publish = (next: InkSignatureValue | null) => {
    if (!commit) return;
    current.current = next;
    setNotice(null);
    setSent((queue) => [...queue, next]);
    const revert = () => setSent([]);
    void Promise.resolve(onAction({ controllerId: commit.controllerId, action: commit.action, args: { ...commit.arguments, [commit.argument]: splitUiTextChunks(JSON.stringify(next), INK_SIGNATURE_LIMITS.maxBytes) } })).then(
      (outcome) => { if ((outcome as { readonly kind?: string } | undefined)?.kind === "refused") revert(); },
      revert,
    );
  };

  const sample = (surface: SVGSVGElement, event: { readonly clientX: number; readonly clientY: number }): [number, number] => {
    const box = surface.getBoundingClientRect(), scale = Math.min(box.width / width, box.height / height) || 1;
    return [(event.clientX - box.left - (box.width - width * scale) / 2) / scale, (event.clientY - box.top - (box.height - height * scale) / 2) / scale];
  };

  const track = (event: React.PointerEvent<SVGSVGElement>) => {
    const held = contact.current;
    if (!held || held.pointerId !== event.pointerId) return null;
    const coalesced = event.nativeEvent.getCoalescedEvents?.() ?? [];
    for (const item of coalesced.length ? coalesced : [event]) held.samples.push(sample(event.currentTarget, item));
    return held;
  };

  const finish = (event: React.PointerEvent<SVGSVGElement>) => {
    const held = track(event);
    if (!held) return;
    contact.current = null;
    setLive(null);
    const next = appendInkStroke(current.current, normalizeInkStroke(held.samples, width, height));
    if ("limit" in next) setNotice(text.full);
    else publish(next.value);
  };

  return (
    <SharedBorderRow orientation="vertical"
      role="group"
      aria-label={document.label}
      className="w-full"
      onKeyDown={(event) => {
        if (!drawable || !strokes.length || event.key.toLowerCase() !== "z" || !(event.ctrlKey || event.metaKey) || (event.target as Element).tagName === "INPUT") return;
        event.preventDefault();
        publish(undoInkStroke(current.current));
      }}
    >
      <svg data-shared-border-cell=""
        viewBox={`0 0 ${width} ${height}`}
        preserveAspectRatio="xMidYMid meet"
        role="img"
        aria-label={`${document.label}: ${status}`}
        tabIndex={drawable ? 0 : -1}
        aria-disabled={document.disabled || undefined}
        className={`bg-background text-foreground focus-visible:outline-ring w-full select-none focus-visible:outline-2 ${drawable ? "cursor-crosshair touch-none" : ""} ${document.disabled ? "opacity-50" : ""}`}
        style={{ aspectRatio: `${width} / ${height}` }}
        onPointerDown={(event) => {
          if (!drawable || contact.current || event.button > 0) return;
          event.preventDefault();
          event.currentTarget.focus({ preventScroll: true });
          event.currentTarget.setPointerCapture?.(event.pointerId);
          contact.current = { pointerId: event.pointerId, samples: [sample(event.currentTarget, event)] };
          setLive(normalizeInkStroke(contact.current.samples, width, height));
        }}
        onPointerMove={(event) => {
          const held = track(event);
          if (held) setLive(normalizeInkStroke(held.samples, width, height));
        }}
        onPointerUp={finish}
        onPointerCancel={(event) => {
          if (contact.current?.pointerId !== event.pointerId) return;
          contact.current = null;
          setLive(null);
        }}
      >
        {[...strokes, ...(live ? [live] : [])].map((stroke, index) => (
          <path key={index} d={inkStrokePath(stroke)} fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="round" strokeLinejoin="round" vectorEffect="non-scaling-stroke" />
        ))}
      </svg>
      <SharedBorderRowCell role="status" aria-live="polite" className="text-muted-foreground text-xs [overflow-wrap:anywhere]">
        {notice ?? (document.reduced && value !== null && commit ? text.reduced : status)}
      </SharedBorderRowCell>
      {commit ? (
        <>
          <SharedBorderRow wrap framed={false}>
            <Button type="button" variant="outline" icon="undo-2" text={text.undo} disabled={!drawable || !strokes.length} onClick={() => publish(undoInkStroke(current.current))} />
            <Button type="button" variant="outline" icon="trash-2" text={text.clear} disabled={document.disabled || !strokes.length} onClick={() => publish(null)} />
          </SharedBorderRow>
          <SharedBorderRow as="form" wrap framed={false}
            onSubmit={(event) => {
              event.preventDefault();
              if (document.disabled) return;
              const typed = typedInkSignature(name, INK_SIGNATURE_LIMITS.width, INK_SIGNATURE_LIMITS.height);
              if (typed.unsupported.length) setNotice(text.undrawable(typed.unsupported.join(" ")));
              else if (typed.value) publish(typed.value);
            }}
          >
            <Input id={inputId} rootClassName="min-w-0 flex-auto basis-36" className="min-w-0" aria-label={text.name} placeholder={text.name} autoComplete="name" maxLength={INK_SIGNATURE_LIMITS.maxNameLength} disabled={document.disabled} value={name} onChange={(event) => setName(event.target.value)} />
            <Button type="submit" variant="outline" icon="check" text={text.use} disabled={document.disabled || !name.trim()} />
          </SharedBorderRow>
        </>
      ) : null}
    </SharedBorderRow>
  );
}
