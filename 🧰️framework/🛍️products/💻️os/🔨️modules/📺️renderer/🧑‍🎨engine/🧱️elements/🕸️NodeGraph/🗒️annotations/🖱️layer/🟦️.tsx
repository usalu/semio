/** 🖼️ Draws comments and frames between the graph shapes and the graph texts, and lets a person drag, resize, edit and remove them by pointer, key or list.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | annotations}.
 */

import { editorCanvasOwnsKey } from "../../../⌨️editor-input/🟦️.ts";
import { SharedBorderRow } from "@semio-tech/ui-react";
import * as React from "../../../⚛️react-port/🟦️.ts";
import { catalogueText } from "../../🧩️extension-texts/🟦️.ts";
import LABELS from "../🗣️labels/🔣️.json";
import {
  ANNOTATION_COLORS, ANNOTATION_HUES, ANNOTATION_TINT, annotationBox, annotationCreateKey, annotationFragment, annotationKeyIntent, annotationLook, annotationMembers, annotationMoveOperation, annotationScope, boxIndex, clampAnnotationSize,
  createOperation, deleteOperation, duplicateOperation, newAnnotation, nodeBoxes, paramOperation, parseAnnotations, viewRect,
  type Annotation, type AnnotationColor, type AnnotationKind, type AnnotationOperation, type Camera, type Size,
} from "../🟦️.ts";

type SceneNode = { readonly id: string; readonly x: number; readonly y: number; readonly width: number; readonly height: number };
/** 🙋️ A creation asked for elsewhere: the editor opens on the annotation of this kind that was not there yet. */
export type AnnotationEditRequest = { readonly kind: AnnotationKind; readonly known: ReadonlySet<string> };

export type AnnotationLayerProps = {
  readonly capabilitiesJson: string | null | undefined;
  readonly nodes: readonly SceneNode[];
  readonly selection: readonly string[];
  readonly camera: Camera;
  readonly size: Size;
  readonly editable: boolean;
  readonly language: string;
  readonly request: AnnotationEditRequest | null;
  readonly onRequested: () => void;
  readonly onEdit: (operations: readonly AnnotationOperation[]) => void;
  /** Selects `ids` and runs the app's copy or cut over that selection; without it only a lone annotation is copied. */
  readonly onClipboard?: (verb: "copy" | "cut", ids: readonly string[]) => void;
  readonly onWheel?: (event: React.WheelEvent<HTMLElement>) => void;
};

/** 🎲️ A name no other person's new annotation or gesture takes. */
export function annotationToken(): string {
  return Array.from(crypto.getRandomValues(new Uint8Array(6)), (byte) => byte.toString(16).padStart(2, "0")).join("");
}

export function annotationLabels(language: string) {
  const text = (key: Exclude<keyof typeof LABELS, "colors">): string => catalogueText(LABELS[key], language);
  return { text, color: (color: AnnotationColor): string => catalogueText(LABELS.colors[color], language) };
}

const tint = (color: AnnotationColor) => `color-mix(in srgb, ${ANNOTATION_HUES[color]} ${ANNOTATION_TINT * 100}%, transparent)`;

type Drag = { readonly id: string; readonly resize: boolean; readonly x: number; readonly y: number; readonly dx: number; readonly dy: number; readonly members: readonly string[] };

export function AnnotationLayer({ capabilitiesJson, nodes, selection, camera, size, editable, language, request, onRequested, onEdit, onClipboard, onWheel }: AnnotationLayerProps) {
  const annotations = React.useMemo(() => parseAnnotations(capabilitiesJson), [capabilitiesJson]);
  const boxes = React.useMemo(() => nodeBoxes(nodes), [nodes]);
  const near = React.useMemo(() => boxIndex(boxes), [boxes]);
  const places = React.useMemo(() => boxIndex(annotations.map(annotationBox)), [annotations]);
  const byId = React.useMemo(() => new Map(annotations.map((annotation) => [annotation.id, annotation])), [annotations]);
  const [drag, setDrag] = React.useState<Drag | null>(null);
  const moving = React.useMemo(() => new Set(drag?.members), [drag?.members]);
  const [editing, setEditing] = React.useState<string | null>(null);
  const rootRef = React.useRef<HTMLDivElement>(null);
  const labels = annotationLabels(language);
  const keysId = React.useId();
  const entryRef = React.useRef<HTMLButtonElement | null>(null);
  const closeEditor = () => {
    setEditing(null);
    entryRef.current?.focus({ preventScroll: true });
    entryRef.current = null;
  };
  const name = (annotation: Annotation) => `${labels.text(annotation.kind === "canvasFrame" ? "frame" : "comment")}: ${annotation.text.replace(/\s+/g, " ")}`;

  const create = (kind: AnnotationKind) => {
    const chosen = boxes.filter((box) => selection.includes(box.id));
    const made = newAnnotation(kind, { x: camera.x, y: camera.y }, chosen, labels.text(kind === "canvasFrame" ? "frame" : "comment"), annotationToken());
    onEdit([createOperation(made)]);
  };
  const createRef = React.useRef(create);
  createRef.current = create;

  React.useEffect(() => {
    const host = rootRef.current?.closest<HTMLElement>('[role="application"]');
    if (!host || !editable) return;
    const onKey = (event: Event) => {
      const key = event as KeyboardEvent;
      const kind = annotationCreateKey(key);
      if (!kind || !editorCanvasOwnsKey(host, key)) return;
      key.preventDefault();
      createRef.current(kind);
    };
    host.addEventListener("keydown", onKey);
    return () => host.removeEventListener("keydown", onKey);
  }, [editable]);

  React.useEffect(() => {
    if (!request) return;
    const made = annotations.find((annotation) => annotation.kind === request.kind && !request.known.has(annotation.id));
    if (!made) return;
    setEditing(made.id);
    onRequested();
  }, [annotations, request, onRequested]);

  const keyRef = React.useRef((_: React.KeyboardEvent, __: Annotation) => {});
  keyRef.current = (event, target) => {
    const intent = annotationKeyIntent(event, target, annotationMembers(target, boxes, annotations), annotationToken(), selection);
    if (!intent) return;
    event.preventDefault();
    event.stopPropagation();
    if (intent.type === "copy" || intent.type === "cut") {
      if (intent.type === "cut" && !editable) return;
      if (onClipboard) onClipboard(intent.type, intent.ids);
      else if (intent.type === "copy") void navigator.clipboard?.writeText(annotationFragment(target));
    } else if (!editable) return;
    else if (intent.type === "edit") {
      entryRef.current = event.currentTarget as HTMLButtonElement;
      setEditing(target.id);
    }
    else if (intent.type === "rows") onEdit(intent.operations);
  };

  const entries = React.useMemo(
    () => (
      <ul data-shared-border-cells="" data-orientation="vertical" className="m-0 list-none p-0">
        {annotations.map((annotation) => (
          <li key={annotation.id} data-shared-border-cell="">
            <button type="button" className="w-full px-single py-1 text-left hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 pointer-coarse:min-h-11" aria-describedby={keysId} data-annotation-entry={annotation.id} onKeyDown={(event) => keyRef.current(event, annotation)} onClick={(event) => { if (editable) { entryRef.current = event.currentTarget; setEditing(annotation.id); } }}>
              {name(annotation)}
            </button>
          </li>
        ))}
      </ul>
    ),
    [annotations, editable, language, keysId],
  );

  const startDrag = (event: React.PointerEvent<HTMLElement>, target: Annotation, resize: boolean) => {
    if (!editable || event.button !== 0) return;
    event.stopPropagation();
    event.currentTarget.setPointerCapture?.(event.pointerId);
    setDrag({ id: target.id, resize, x: event.clientX, y: event.clientY, dx: 0, dy: 0, members: resize ? [target.id] : annotationMembers(target, boxes, annotations) });
  };
  const moveDrag = (event: React.PointerEvent) => {
    if (drag) setDrag({ ...drag, dx: (event.clientX - drag.x) / camera.zoom, dy: (event.clientY - drag.y) / camera.zoom });
  };
  const endDrag = () => {
    if (!drag) return;
    const target = byId.get(drag.id);
    setDrag(null);
    if (!target || (Math.abs(drag.dx) < 1 && Math.abs(drag.dy) < 1)) return;
    onEdit(drag.resize
      ? [paramOperation(target.id, "width", clampAnnotationSize(target.width + drag.dx)), paramOperation(target.id, "height", clampAnnotationSize(target.height + drag.dy))]
      : [annotationMoveOperation(target, Math.round(drag.dx), Math.round(drag.dy), annotationToken())]);
  };

  const dragged = (annotation: Annotation): Annotation => {
    if (!drag) return annotation;
    if (drag.resize) return annotation.id === drag.id ? { ...annotation, width: clampAnnotationSize(annotation.width + drag.dx), height: clampAnnotationSize(annotation.height + drag.dy) } : annotation;
    return moving.has(annotation.id) ? { ...annotation, x: annotation.x + drag.dx, y: annotation.y + drag.dy } : annotation;
  };
  const view = viewRect(camera, size);
  const shown = places(view).map((box) => byId.get(box.id)!);
  const listed = new Set(shown);
  for (const id of moving) if (byId.has(id) && !listed.has(byId.get(id)!)) shown.push(byId.get(id)!);
  const looks = [...shown].sort((a, b) => b.width * b.height - a.width * a.height).map((annotation) => ({ annotation, look: annotationLook(dragged(annotation), camera, size, near) }));
  const carried = drag && !drag.resize ? near({ ...view, left: view.left - drag.dx, top: view.top - drag.dy }).filter((box) => moving.has(box.id) && !byId.has(box.id)) : [];
  const edited = editing ? byId.get(editing) : undefined;
  const pointer = { onPointerMove: moveDrag, onPointerUp: endDrag, onPointerCancel: () => setDrag(null), onWheel };

  return (
    <div ref={rootRef} className="pointer-events-none absolute inset-0 overflow-hidden" data-graph-annotations={annotations.length}>
      {looks.map(({ annotation, look }) => (
        <div key={annotation.id} aria-hidden="true" data-annotation={annotation.id} data-annotation-level={look.level} className="absolute border" style={{ ...look.rect, borderColor: ANNOTATION_HUES[annotation.color], background: tint(annotation.color) }} />
      ))}
      {carried.map((box) => {
        const rect = annotationLook({ id: box.id, kind: "canvasComment", x: box.left + drag!.dx, y: box.top + drag!.dy, width: box.width, height: box.height, text: "", color: "neutral" }, camera, size, near).rect;
        return <div key={box.id} aria-hidden="true" data-annotation-carried={box.id} className="absolute border border-dashed border-foreground" style={rect} />;
      })}
      {looks.map(({ annotation, look }) => (
        <React.Fragment key={annotation.id}>
          {look.text ? (
            <span aria-hidden="true" data-annotation-text={annotation.id} className="absolute overflow-hidden text-foreground" style={{ left: look.text.left, top: look.text.top, width: look.text.width, height: look.text.height, fontSize: look.px, lineHeight: `${Math.round(look.px * 1.35)}px`, whiteSpace: look.lines > 1 ? "pre-wrap" : "nowrap", textOverflow: "ellipsis", fontWeight: annotation.kind === "canvasFrame" ? 600 : 400 }}>
              {look.text.shown}
            </span>
          ) : null}
          {editable ? (
            <button type="button" tabIndex={-1} aria-hidden="true" data-annotation-handle={annotation.id} className="pointer-events-auto absolute z-[35] cursor-move bg-transparent" style={look.text ? { left: look.text.left, top: look.text.top, width: look.text.width, height: look.text.height } : { left: look.rect.left, top: look.rect.top, width: look.rect.width, height: Math.min(look.rect.height, 16) }}
              onPointerDown={(event) => startDrag(event, annotation, false)} onDoubleClick={() => setEditing(annotation.id)} onContextMenu={(event) => { event.preventDefault(); event.stopPropagation(); setEditing(annotation.id); }} {...pointer} />
          ) : null}
          {editable && look.level !== "far" ? (
            <button type="button" tabIndex={-1} aria-hidden="true" title={labels.text("resize")} data-annotation-resize={annotation.id} className="pointer-events-auto absolute z-[35] h-3 w-3 cursor-nwse-resize border bg-background" style={{ left: look.rect.left + look.rect.width - 12, top: look.rect.top + look.rect.height - 12, borderColor: ANNOTATION_HUES[annotation.color] }}
              onPointerDown={(event) => startDrag(event, annotation, true)} {...pointer} />
          ) : null}
        </React.Fragment>
      ))}
      <section className="sr-only focus-within:not-sr-only focus-within:pointer-events-auto focus-within:absolute focus-within:left-0 focus-within:top-0 focus-within:z-50 focus-within:max-w-full" aria-label={labels.text("list")}>
        <SharedBorderRow orientation="vertical" className="max-w-full bg-background [overflow-wrap:anywhere]">
          <p id={keysId} data-shared-border-cell="" className="m-0 px-single py-1">{labels.text("keys")}</p>
          <div data-shared-border-cell="" className="min-h-0 overflow-y-auto overscroll-contain" style={{ maxHeight: Math.max(0, size.h / 2) }}>{entries}</div>
          {editable ? (
            <SharedBorderRow framed={false} wrap data-shared-border-cell="">
              {(["canvasComment", "canvasFrame"] as const).map((kind) => (
                <button key={kind} data-shared-border-cell="" type="button" className={actionClass} onClick={() => create(kind)}>
                  {labels.text(kind === "canvasFrame" ? "addFrame" : "addComment")}
                </button>
              ))}
            </SharedBorderRow>
          ) : null}
        </SharedBorderRow>
      </section>
      {edited && editable ? (
        <AnnotationEditor key={edited.id} annotation={edited} title={name(edited)} labels={labels} at={annotationLook(edited, camera, size, near).rect} size={size}
          onClose={closeEditor}
          onApply={(text, color) => {
            const operations = [...(text === null ? [] : [paramOperation(edited.id, "text", text)]), ...(color === null ? [] : [paramOperation(edited.id, "color", color)])];
            if (operations.length > 0) onEdit(operations);
            closeEditor();
          }}
          onDuplicate={() => { onEdit([duplicateOperation(annotationScope(edited.id, annotationMembers(edited, boxes, annotations), selection, false))]); closeEditor(); }}
          onDelete={() => { onEdit([deleteOperation(edited.id)]); closeEditor(); }}
        />
      ) : null}
    </div>
  );
}

const actionClass = "min-h-6 min-w-0 max-w-full flex-[1_1_auto] px-single py-1 hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 pointer-coarse:min-h-11 [overflow-wrap:anywhere]";

function AnnotationEditor({ annotation, title, labels, at, size, onApply, onClose, onDuplicate, onDelete }: {
  readonly annotation: Annotation;
  readonly title: string;
  readonly labels: ReturnType<typeof annotationLabels>;
  readonly at: { readonly left: number; readonly top: number };
  readonly size: Size;
  readonly onApply: (text: string | null, color: AnnotationColor | null) => void;
  readonly onClose: () => void;
  readonly onDuplicate: () => void;
  readonly onDelete: () => void;
}) {
  const [text, setText] = React.useState(annotation.text);
  const [color, setColor] = React.useState(annotation.color);
  const [opened] = React.useState(annotation);
  const apply = () => onApply(text === opened.text ? null : text, color === opened.color ? null : color);
  const left = Math.max(0, Math.min(at.left, size.w - 256));
  const top = Math.max(0, Math.min(at.top, size.h - 192));
  return (
    <SharedBorderRow as="form" orientation="vertical" aria-label={title} data-annotation-editor={annotation.id}
      className="pointer-events-auto z-50 w-64 max-w-full bg-background text-xs text-foreground"
      style={{ position: "absolute", left, top, maxWidth: size.w - left, maxHeight: size.h - top }}
      onSubmit={(event) => { event.preventDefault(); apply(); }}
      onKeyDown={(event) => {
        event.stopPropagation();
        if (event.nativeEvent.isComposing) return;
        if (event.key === "Escape") { event.preventDefault(); onClose(); }
        else if (event.key === "Enter" && !event.shiftKey && (event.target as Element).tagName === "TEXTAREA") { event.preventDefault(); apply(); }
      }}
    >
      <SharedBorderRow framed={false} orientation="vertical" className="min-h-0 overflow-y-auto overscroll-contain">
        <textarea autoFocus data-shared-border-cell="" aria-label={labels.text("text")} rows={3} className="w-full min-w-0 shrink-0 resize-y bg-background px-single py-1 focus-visible:outline-2 focus-visible:-outline-offset-2" value={text} onChange={(event) => setText(event.target.value)} onFocus={(event) => event.target.select()} />
        <SharedBorderRow as="fieldset" framed={false} data-shared-border-cell="" wrap className="m-0 shrink-0 p-0">
          <legend className="sr-only">{labels.text("color")}</legend>
          {ANNOTATION_COLORS.map((choice) => (
            <label key={choice} data-shared-border-cell="" title={labels.color(choice)} className="relative flex min-h-6 min-w-6 flex-1 items-center justify-center has-[:focus-visible]:outline-2 has-[:focus-visible]:-outline-offset-2 pointer-coarse:min-h-11 pointer-coarse:min-w-11">
              <input type="radio" name="annotation-color" className="absolute inset-0 m-0 size-full cursor-pointer opacity-0" aria-label={labels.color(choice)} checked={choice === color} onChange={() => setColor(choice)} />
              <span aria-hidden="true" className={`pointer-events-none size-3 rounded-full forced-colors:[forced-color-adjust:none] ${choice === color ? "outline-2 outline-offset-2 outline-foreground" : ""}`} style={{ background: ANNOTATION_HUES[choice] }} />
            </label>
          ))}
        </SharedBorderRow>
        <SharedBorderRow framed={false} data-shared-border-cell="" wrap className="shrink-0">
          <button type="button" data-shared-border-cell="" className={actionClass} onClick={onDelete}>{labels.text("delete")}</button>
          <button type="button" data-shared-border-cell="" className={actionClass} onClick={onDuplicate}>{labels.text("duplicate")}</button>
          <button type="button" data-shared-border-cell="" className={actionClass} onClick={onClose}>{labels.text("cancel")}</button>
          <button type="submit" data-shared-border-cell="" className={`${actionClass} font-semibold`}>{labels.text("apply")}</button>
        </SharedBorderRow>
      </SharedBorderRow>
    </SharedBorderRow>
  );
}
