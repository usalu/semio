import { parsePixelLayerSelectionV1 } from "@semio-tech/framework/pixels/selection";
import { applyLiftCoverageV1, createTransformPreviewResourcesV1, encodeTransformPreviewV1 } from "./🫙️preview-resources/🟦️.ts";
/** 🕹️ The React side of the move, free transform and crop tools: handles, pointer and keyboard, the local preview and the one
 * command a commit dispatches. */
import { unlessHeld } from "../../📏️view-aids/🟦️.tsx";
import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent, type RefObject, type WheelEvent } from "../../../⚛️react-port/🟦️.ts";
import { useTranslation, sharedBorderlessBoxProps, SharedBorderRow } from "@semio-tech/ui-react";
import { invert } from "../../../../../../../../../🔨️modules/🔲️pixels/🔁️resample/🟦️.ts";
import { apply, controls, corners, cropDrag, cropHit, cropKeyStep, cycleFocus, describe, drag, focusName, handleLocal, hitTest, IDENTITY, initialState, isIdentity, keyStep, moveDelta, multiply, PIVOT_FOCUS, surround, translation, type CropHandle, type CropRect, type FreeState, type Handle, type Matrix, type Point, type Snap } from "../../../../../../../../../🔨️modules/🗺️surface/🎨️paint/🔄️transform-gesture/🟦️.ts";
import { preparePixelSourceBytes } from "../📥️source/🟦️.ts";
import { parsePaint2dAssets } from "../../🖼️images/🟦️.ts";
import type { ObservedCameraRefV1 } from "../../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import { documentCanvas, hidePreviewed, punchPreviewed, REMAINDER_KEY, spanBounds, transformSubjects, type SelectionSpans, type Subject, type TransformPreview, type TransformTool } from "./🟦️.ts";
import { autoSelectArmed, pickedSelection, resolveSelection, type PendingSelection, type PickHit } from "../../../../../../../../../🔨️modules/🗺️surface/🎨️paint/👆️auto-pick/🟦️.ts";
import { world3dSelectionActionArgs } from "../../../🌐️World3dHost/🖱️interaction-domain-args/🟦️.ts";

const labels = {
  en: {
    transformMove: "Move", transformFree: "Free Transform", transformCrop: "Crop", flipHorizontal: "Flip Horizontal", flipVertical: "Flip Vertical", apply: "Apply", cancel: "Cancel",
    applied: "Applied", cancelled: "Cancelled", refused: "The change could not be applied. Try again.", none: "Select an editable layer",
    keys: {
      transformMove: "Drag to move the layer or the selected pixels. Arrows move 1 pixel, Shift and arrows 10. Enter selects the layer at the view centre, Shift and Enter add or remove it.",
      transformFree: "Drag handles to scale, outside a corner to rotate, Control-drag an edge to skew. Tab cycles handles and pivot, arrows move, Alt and arrows resize, comma and period rotate, h and v flip, Enter applies, Escape cancels.",
      transformCrop: "Drag a rectangle or its handles. Arrows move it, Alt and arrows resize, Enter crops the canvas, Escape cancels.",
    },
  },
  de: {
    transformMove: "Verschieben", transformFree: "Frei transformieren", transformCrop: "Zuschneiden", flipHorizontal: "Horizontal spiegeln", flipVertical: "Vertikal spiegeln", apply: "Anwenden", cancel: "Abbrechen",
    applied: "Angewendet", cancelled: "Abgebrochen", refused: "Die Änderung konnte nicht angewendet werden. Erneut versuchen.", none: "Eine bearbeitbare Ebene auswählen",
    keys: {
      transformMove: "Ziehen verschiebt die Ebene oder die ausgewählten Pixel. Pfeiltasten verschieben um 1 Pixel, Umschalt und Pfeiltasten um 10. Eingabe wählt die Ebene in der Ansichtsmitte, Umschalt und Eingabe fügen sie hinzu oder entfernen sie.",
      transformFree: "Anfasser ziehen skaliert, außerhalb einer Ecke ziehen dreht, Strg-Ziehen an einer Kante neigt. Tabulator wechselt Anfasser und Drehpunkt, Pfeiltasten verschieben, Alt und Pfeiltasten ändern die Größe, Komma und Punkt drehen, h und v spiegeln, Eingabe wendet an, Escape bricht ab.",
      transformCrop: "Ein Rechteck oder seine Anfasser ziehen. Pfeiltasten verschieben es, Alt und Pfeiltasten ändern die Größe, Eingabe schneidet die Leinwand zu, Escape bricht ab.",
    },
  },
} as const;

const ARROWS: Readonly<Record<string, Point>> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
const invert2d = (matrix: Matrix): Matrix | null => { try { return invert(matrix); } catch { return null; } };

type Gesture = Readonly<{ pointerId: number; from: Point }> & Readonly<{ handle: Handle; start: FreeState } | { crop: CropHandle; start: CropRect }>;

async function decode(data: Readonly<{ mime?: string; data: string }>, signal: AbortSignal): Promise<ImageBitmap> {
  const bytes = await preparePixelSourceBytes(data.data, { signal, onProgress: () => {} });
  return createImageBitmap(new Blob([bytes], { type: data.mime ?? "" }));
}

/** ✂️ Splits a layer's picture into the selected pixels and what stays behind, a slice of the selection at a time. */
async function lift(bitmap: ImageBitmap, selection: SelectionSpans, signal: AbortSignal): Promise<Readonly<{ lifted: HTMLCanvasElement; remainder: Uint8Array }> | null> {
  const box = spanBounds(selection);
  if (!box || bitmap.width !== selection.width || bitmap.height !== selection.height) return null;
  const whole = document.createElement("canvas"), lifted = document.createElement("canvas");
  whole.width = bitmap.width; whole.height = bitmap.height; lifted.width = box.width; lifted.height = box.height;
  let retained = false;
  try {
  const source = whole.getContext("2d", { willReadFrequently: true }), target = lifted.getContext("2d");
  if (!source || !target) return null;
  source.drawImage(bitmap, 0, 0);
  const stays = source.getImageData(0, 0, bitmap.width, bitmap.height), moves = source.getImageData(box.x, box.y, box.width, box.height);
  const coverage = new Uint8Array(box.width * box.height);
  let budget = 0;
  for (const span of selection.spans) {
    for (let index = span.start; index < span.start + span.length; index++) {
      const x = (index % selection.width) - box.x, y = Math.floor(index / selection.width) - box.y;
      if (x >= 0 && y >= 0 && x < box.width && y < box.height) coverage[y * box.width + x] = span.coverage;
      stays.data[index * 4 + 3] = Math.round((stays.data[index * 4 + 3]! * (255 - span.coverage)) / 255);
      if (++budget % 262144 === 0) await new Promise<void>(resolve => setTimeout(resolve, 0));
      if (signal.aborted) return null;
    }
  }
  if (!(await applyLiftCoverageV1(moves.data, coverage, signal))) return null;
  target.putImageData(moves, 0, 0);
  source.putImageData(stays, 0, 0);
  const remainder = await encodeTransformPreviewV1(whole, signal);
  if (!remainder || signal.aborted) return null;
  retained = true;
  return { lifted, remainder };
  } finally {
    whole.width = 0; whole.height = 0;
    if (!retained) { lifted.width = 0; lifted.height = 0; }
  }
}

type PreviewSession = Readonly<{ syncDocumentJson(json: string): void; uploadRasterImageKey(key: string, bytes: Uint8Array): void; holdsRasterImageKey(key: string): boolean; releaseRasterImageKey(key: string): void; renderFrame(): unknown }>;
/** 🖼️ How many frames a punched picture may take to decode before the preview keeps the source pixels. */
const DECODE_FRAMES = 600;

const remainderOwners = new WeakMap<PreviewSession, object>();

/** 🎭️ Applies an overlay's preview to the composite without blocking: a punched picture shows once the session has decoded it.
 * `synced` is the host's record of the document the session holds. */
export function useTransformPreview(session: RefObject<PreviewSession | null>, documentJson: string, synced: { current: string | null }): (preview: TransformPreview) => void {
  const latest = useRef(documentJson);
  latest.current = documentJson;
  const turn = useRef(0);
  const owner = useRef<object>({});
  const frame = useRef<number | null>(null);
  const stop = useCallback(() => {
    turn.current++;
    if (frame.current !== null) cancelAnimationFrame(frame.current);
    frame.current = null;
  }, []);
  useEffect(() => stop, [stop]);
  return useCallback(({ hidden, punched }: TransformPreview) => {
    stop();
    const current = session.current, mine = turn.current;
    if (!current) return;
    const show = (json: string) => { current.syncDocumentJson(json); synced.current = latest.current; current.renderFrame(); };
    const plain = () => hidePreviewed(latest.current, hidden);
    const ownsRemainder = () => remainderOwners.get(current) === owner.current;
    const restore = () => {
      try { show(plain()); }
      finally {
        if (ownsRemainder()) {
          remainderOwners.delete(current);
          current.releaseRasterImageKey(REMAINDER_KEY);
        }
      }
    };
    if (!punched) {
      const currentOwner = remainderOwners.get(current);
      if (hidden.length === 0 && currentOwner && !ownsRemainder()) return;
      restore();
      return;
    }
    current.uploadRasterImageKey(REMAINDER_KEY, punched.png);
    remainderOwners.set(current, owner.current);
    let frames = 0;
    const wait = () => {
      if (turn.current !== mine || session.current !== current || !ownsRemainder()) return;
      frame.current = null;
      if (current.holdsRasterImageKey(REMAINDER_KEY)) { show(punchPreviewed(plain(), punched.layerId)); return; }
      if (++frames >= DECODE_FRAMES) { restore(); return; }
      current.renderFrame();
      frame.current = requestAnimationFrame(wait);
    };
    wait();
  }, [session, stop, synced]);
}

export function TransformOverlay({ tool, documentJson, assetsJson, assetExtentsJson, selectionJson, pixelSelectionJson, paintTarget, camera, container, dispatch, onWheel, onPreview, snap = point => point, autoSelect, pick }: {
  readonly tool: TransformTool;
  readonly documentJson: string;
  readonly assetsJson: string;
  readonly assetExtentsJson: string;
  readonly selectionJson: string;
  readonly pixelSelectionJson?: string;
  readonly paintTarget: "pixels" | "mask";
  readonly camera: ObservedCameraRefV1;
  readonly container: RefObject<HTMLDivElement | null>;
  readonly dispatch: (action: string, args?: Record<string, unknown>) => void | Promise<unknown>;
  readonly onWheel: (event: WheelEvent<HTMLDivElement>) => void;
  readonly onPreview: (preview: TransformPreview) => void;
  /** 🧲️ Snaps a point in document coordinates to the view's grid and guides. */
  readonly snap?: Snap;
  readonly autoSelect: boolean;
  /** 👆️ The topmost layer with pixels under a point of the view. */
  readonly pick: (at: Point) => PickHit | null;
}) {
  const { i18n } = useTranslation();
  const language = i18n.resolvedLanguage?.split("-")[0];
  const locale = language === "en" || language === "de" ? language : undefined;
  const text = locale && labels[locale];
  const selection = useMemo<SelectionSpans | null>(() => {
    try { return pixelSelectionJson ? (parsePixelLayerSelectionV1(JSON.parse(pixelSelectionJson)) as SelectionSpans) : null; } catch { return null; }
  }, [pixelSelectionJson]);
  const incoming = useMemo<readonly string[]>(() => { try { return JSON.parse(selectionJson) as string[]; } catch { return []; } }, [selectionJson]);
  const [pending, setPending] = useState<PendingSelection | null>(null);
  const pendingOwner = useRef<PendingSelection | null>(null);
  const activePick = useRef<PendingSelection | null>(null);
  const pumpPick = useRef<() => void>(() => {});
  const queuedMove = useRef<{ owner: PendingSelection; layerId: string; dx: number; dy: number } | null>(null);
  const alive = useRef(true);
  const deliverMove = useRef<(layerId: string, dx: number, dy: number) => void>(() => {});
  const resolved = pendingOwner.current && pending ? { ids: pending.ids, pending } : resolveSelection(pending, incoming);
  const resolvedKey = JSON.stringify(resolved.ids);
  const selectedIds = useMemo(() => JSON.parse(resolvedKey) as string[], [resolvedKey]);
  const picking = useRef(false);
  useEffect(() => { if (!pendingOwner.current && pending && !resolved.pending) setPending(null); });
  useEffect(() => { alive.current = true; return () => { alive.current = false; pendingOwner.current = null; activePick.current = null; queuedMove.current = null; }; }, []);

  const subjects = useMemo(() => transformSubjects(documentJson, assetExtentsJson, selectedIds, tool, paintTarget, selection), [documentJson, assetExtentsJson, selectedIds, tool, paintTarget, selection]);
  const page = useMemo(() => documentCanvas(documentJson), [documentJson]);
  const bounds = tool === "transformCrop" ? page : null;
  const subjectKey = JSON.stringify([tool, subjects, bounds]);
  const [edit, setEdit] = useState<{ key: string; state: FreeState | null; crop: CropRect | null; committed: boolean }>({ key: "", state: null, crop: null, committed: false });
  const current = edit.key === subjectKey ? edit : { key: subjectKey, state: subjects[0] ? initialState(subjects[0].frame) : null, crop: bounds, committed: false };
  const latest = useRef(current);
  latest.current = current;
  const change = (next: Partial<typeof current>) => { latest.current = { ...latest.current, ...next }; setEdit(latest.current); };
  const [focus, setFocus] = useState(0);
  const [announcement, setAnnouncement] = useState("");
  const [redraw, setRedraw] = useState(0);
  const gesture = useRef<Gesture | null>(null);
  const tabReleased = useRef(false);
  const overlay = useRef<HTMLCanvasElement>(null);
  const resources = useRef<ReturnType<typeof createTransformPreviewResourcesV1> | null>(null);
  useEffect(() => camera.subscribe(() => setRedraw(value => value + 1)), [camera]);
  const moved = !!current.state && !isIdentity(current.state);

  useEffect(() => { setFocus(0); if (picking.current) picking.current = false; else gesture.current = null; }, [subjectKey]);
  useEffect(() => {
    const host = container.current;
    if (!host) return;
    const observer = new ResizeObserver(() => setRedraw(value => value + 1));
    observer.observe(host);
    return () => observer.disconnect();
  }, [container]);
  const hidden = moved ? subjects.filter(subject => !subject.selection).map(subject => subject.layerId) : [];
  const punchedSubject = moved ? subjects.find(subject => subject.selection === "pixels") : undefined;
  const selectionSource = punchedSubject ? pixelSelectionJson : undefined;
  const png = selectionSource && resources.current?.remainders.get(`selection:${selectionSource}`);
  const previewKey = JSON.stringify([documentJson.length, hidden, png && punchedSubject ? punchedSubject.layerId : null, pixelSelectionJson?.length]);
  useEffect(() => { onPreview({ hidden, punched: png && punchedSubject ? { layerId: punchedSubject.layerId, png } : null }); }, [previewKey, documentJson, png]);
  useEffect(() => () => onPreview({ hidden: [], punched: null }), []);
  useEffect(() => {
    if (!moved) return;
    const controller = new AbortController();
    const owned = createTransformPreviewResourcesV1();
    resources.current = owned;
    const assets = parsePaint2dAssets(assetsJson);
    void (async () => {
      for (const subject of subjects) {
        for (const picture of subject.images) {
          const key = subject.selection ? `selection:${selectionSource}` : picture.key, asset = assets[picture.key];
          if (!asset?.data || owned.sources.has(key) || (subject.selection && !selection)) continue;
          const image = { mime: asset.mime, data: asset.data };
          if (await owned.add(key, () => decode(image, controller.signal), subject.selection && selection ? bitmap => lift(bitmap, selection, controller.signal) : undefined)) setRedraw(value => value + 1);
          if (controller.signal.aborted) return;
        }
      }
    })().catch(() => {});
    return () => { controller.abort(); owned.dispose(); if (resources.current === owned) resources.current = null; };
  }, [moved, subjectKey, assetsJson, selectionSource]);

  const view = (): Matrix | null => {
    const area = container.current?.getBoundingClientRect(), at = camera.current;
    return area && at ? [at.zoom, 0, 0, at.zoom, area.width / 2 - at.x * at.zoom, area.height / 2 - at.y * at.zoom] : null;
  };
  const screenPoint = (event: PointerEvent<HTMLDivElement>): Point => {
    const area = container.current!.getBoundingClientRect();
    return [event.clientX - area.left, event.clientY - area.top];
  };

  useEffect(() => {
    const canvas = overlay.current, host = container.current, screen = view();
    if (!canvas || !host || !screen) return;
    const area = host.getBoundingClientRect(), dpr = window.devicePixelRatio || 1;
    canvas.width = Math.max(1, Math.round(area.width * dpr)); canvas.height = Math.max(1, Math.round(area.height * dpr));
    canvas.style.width = `${area.width}px`; canvas.style.height = `${area.height}px`;
    const context = canvas.getContext("2d");
    if (!context) return;
    const base = () => context.setTransform(dpr, 0, 0, dpr, 0, 0);
    const square = (at: Point, active: boolean) => { context.fillStyle = active ? "#ffcc00" : "#50a0ff"; context.fillRect(at[0] - 4, at[1] - 4, 8, 8); };
    base();
    context.lineWidth = 1;
    context.strokeStyle = "#50a0ff";
    if (tool === "transformCrop") {
      const rect = current.crop;
      if (!rect) return;
      const [left, top] = apply(screen, [rect.x, rect.y]), [right, bottom] = apply(screen, [rect.x + rect.width, rect.y + rect.height]);
      context.fillStyle = "rgba(0,0,0,0.47)";
      for (const [x0, y0, x1, y1] of surround([left, top, right, bottom], [area.width, area.height])) context.fillRect(x0, y0, x1 - x0, y1 - y0);
      context.strokeRect(left, top, right - left, bottom - top);
      for (let index = 0; index < 8; index++) square(apply(screen, handleLocal({ ...rect, placement: IDENTITY }, index)), false);
      return;
    }
    const state = current.state;
    if (!state) return;
    const onScreen = (subject: Subject) => multiply(screen, multiply(subject.world, multiply(state.delta, subject.frame.placement)));
    for (const subject of moved ? subjects : []) {
      for (const picture of subject.images) {
        const source = resources.current?.sources.get(subject.selection ? `selection:${selectionSource}` : picture.key);
        if (!source) continue;
        base();
        context.transform(...(multiply(onScreen(subject), picture.placement) as [number, number, number, number, number, number]));
        context.drawImage(source, 0, 0);
      }
    }
    if (page) {
      base();
      context.globalCompositeOperation = "source-atop";
      context.fillStyle = "rgba(0,0,0,0.47)";
      const [left, top] = apply(screen, [page.x, page.y]), [right, bottom] = apply(screen, [page.x + page.width, page.y + page.height]);
      for (const [x0, y0, x1, y1] of surround([left, top, right, bottom], [area.width, area.height])) context.fillRect(x0, y0, x1 - x0, y1 - y0);
      context.globalCompositeOperation = "source-over";
    }
    for (const subject of subjects) {
      const full = onScreen(subject);
      base();
      const points = corners(subject.frame, full);
      context.beginPath(); context.moveTo(...(points[0] as [number, number]));
      for (const point of points.slice(1)) context.lineTo(...(point as [number, number]));
      context.closePath(); context.stroke();
      if (tool === "transformFree") {
        for (let index = 0; index < 8; index++) square(apply(full, handleLocal(subject.frame, index)), focus === index + 1);
        context.lineWidth = 2; context.strokeStyle = focus === PIVOT_FOCUS ? "#ffcc00" : "#50a0ff";
        context.beginPath(); context.arc(...(apply(full, state.pivot) as [number, number]), 5, 0, Math.PI * 2); context.stroke();
        context.lineWidth = 1; context.strokeStyle = "#50a0ff";
      }
    }
  }, [subjectKey, current.state, current.crop, focus, redraw, page]);

  if (!text || !locale) return null;
  const cancel = () => {
    queuedMove.current = null;
    gesture.current = null;
    change({ state: subjects[0] ? initialState(subjects[0].frame) : null, crop: bounds, committed: false });
    setFocus(0);
  };
  const send = (action: string, args: Record<string, unknown>) => {
    change({ committed: true });
    const submitted = latest.current;
    setAnnouncement(text.applied);
    const refused = () => { if (latest.current === submitted) cancel(); setAnnouncement(text.refused); };
    void Promise.resolve(dispatch(action, args)).then(result => {
      const kind = result && typeof result === "object" && "kind" in result ? result.kind : undefined;
      if (kind === "refused" || kind === "superseded") refused();
    }, refused);
  };
  const flip = (key: "h" | "v") => {
    const now = latest.current, subject = subjects[0];
    const next = subject && now.state && keyStep(subject.frame, now.state, focus, key, { shift: false, alt: false });
    if (next) { change({ state: next, committed: false }); setAnnouncement(describe(locale, subject.frame, next)); }
  };
  deliverMove.current = (layerId, dx, dy) => send("nudgeLayer", { layerId, dx, dy });
  const offset = (subject: Subject, dx: number, dy: number) => {
    if (subject.selection) send("transformSelection", { layerId: subject.layerId, target: subject.selection, controls: translation(dx, dy, [subject.frame.x, subject.frame.y]), filter: "nearest" });
    else if (pendingOwner.current) {
      const owner = pendingOwner.current, queued = queuedMove.current;
      queuedMove.current = queued?.owner === owner && queued.layerId === subject.layerId ? { ...queued, dx: queued.dx + dx, dy: queued.dy + dy } : { owner, layerId: subject.layerId, dx, dy };
    } else send("nudgeLayer", { layerId: subject.layerId, dx, dy });
  };
  const commit = () => {
    const now = latest.current;
    if (now.committed) return;
    if (tool === "transformCrop") { if (now.crop) send("cropCanvas", { ...now.crop }); return; }
    const subject = subjects[0];
    if (!subject || !now.state || isIdentity(now.state)) return;
    const value = controls(subject.frame, now.state);
    if (!value) return;
    if (subject.selection) send("transformSelection", { layerId: subject.layerId, target: subject.selection, controls: value, filter: "bicubic" });
    else send("transformLayer", { layerId: subject.layerId, controls: value });
  };

  pumpPick.current = () => {
    const owner = pendingOwner.current;
    if (!owner || activePick.current) return;
    activePick.current = owner;
    const settled = (ok: boolean) => {
      if (!alive.current || activePick.current !== owner) return;
      activePick.current = null;
      if (pendingOwner.current !== owner) { pumpPick.current(); return; }
      pendingOwner.current = null; setPending(null);
      if (!ok) { queuedMove.current = null; gesture.current = null; picking.current = false; setAnnouncement(text.refused); return; }
      const queued = queuedMove.current; queuedMove.current = null;
      if (queued?.owner === owner) deliverMove.current(queued.layerId, queued.dx, queued.dy);
    };
    try {
      void Promise.resolve(dispatch("interactionSelect", world3dSelectionActionArgs("layers", "layer", owner.ids, "replace"))).then(result => {
        const kind = result && typeof result === "object" && "kind" in result ? result.kind : undefined;
        settled(kind !== "refused" && kind !== "superseded");
      }, () => settled(false));
    } catch { settled(false); }
  };
  const select = (ids: string[]) => {
    const owner = { previous: pendingOwner.current?.previous ?? incoming, ids };
    if (queuedMove.current) { queuedMove.current = null; setAnnouncement(text.refused); }
    pendingOwner.current = owner; setPending(owner); pumpPick.current();
  };
  const down = (event: PointerEvent<HTMLDivElement>) => {
    const screen = view();
    if (event.button !== 0 || !screen || gesture.current) return;
    event.preventDefault(); event.stopPropagation(); event.currentTarget.focus(); event.currentTarget.setPointerCapture(event.pointerId);
    tabReleased.current = false;
    if (latest.current.committed) cancel();
    const at = screenPoint(event), world = apply(invert2d(screen)!, at), now = latest.current;
    if (tool === "transformCrop") {
      if (now.crop) gesture.current = { pointerId: event.pointerId, from: world, crop: cropHit(now.crop, screen, at), start: now.crop };
      return;
    }
    let subject = subjects[0], state = now.state;
    const pixels = !!selection && selection.layerId === selectedIds[0];
    if (tool === "transformMove" && !pixels && autoSelectArmed(autoSelect, event.ctrlKey || event.metaKey)) {
      const ids = pickedSelection(selectedIds, pick(at), event.shiftKey);
      if (ids) {
        picking.current = true;
        select(ids);
        subject = transformSubjects(documentJson, assetExtentsJson, ids, tool, paintTarget, null)[0];
        state = subject ? initialState(subject.frame) : null;
      }
    }
    const inverse = subject && invert2d(subject.world);
    if (!subject || !inverse || !state) { setAnnouncement(text?.none ?? ""); return; }
    const handle = tool === "transformMove" ? ({ kind: "move" } as const) : hitTest(subject.frame, state, multiply(screen, subject.world), at, event.ctrlKey || event.metaKey);
    if (handle) gesture.current = { pointerId: event.pointerId, from: apply(inverse, world), handle, start: state };
  };
  const move = (event: PointerEvent<HTMLDivElement>) => {
    const active = gesture.current, screen = view();
    if (!active || active.pointerId !== event.pointerId || !screen) return;
    const world = apply(invert2d(screen)!, screenPoint(event));
    const modifiers = { shift: event.shiftKey, ctrl: event.ctrlKey || event.metaKey, alt: event.altKey };
    const aim = unlessHeld(snap, modifiers.ctrl);
    if ("crop" in active) { change({ crop: cropDrag(active.start, active.crop, active.from, world, modifiers.shift, aim) }); return; }
    const subject = subjects[0], inverse = subject && invert2d(subject.world);
    if (!subject || !inverse) return;
    const to = apply(inverse, world);
    const snapped: Snap = point => apply(inverse, aim(apply(subject.world, point)));
    if (tool === "transformMove") {
      const [dx, dy] = moveDelta(active.from, to, modifiers.shift, corners(subject.frame, subject.frame.placement)[0], snapped);
      change({ state: { delta: [1, 0, 0, 1, dx, dy], pivot: active.start.pivot } });
      return;
    }
    const next = drag(subject.frame, active.start, active.handle, active.from, to, modifiers, snapped);
    if (next) { change({ state: next }); setAnnouncement(describe(locale, subject.frame, next)); }
  };
  const up = (event: PointerEvent<HTMLDivElement>) => {
    const active = gesture.current;
    if (!active || active.pointerId !== event.pointerId) return;
    move(event);
    gesture.current = null;
    if (event.currentTarget.hasPointerCapture(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId);
    const subject = subjects[0], state = latest.current.state;
    if (tool === "transformMove" && subject && state && !isIdentity(state)) offset(subject, state.delta[4], state.delta[5]);
  };
  const abort = () => {
    const active = gesture.current;
    if (!active) return;
    gesture.current = null;
    change("crop" in active ? { crop: active.start } : { state: active.start });
  };
  const abortPointer = (event: PointerEvent<HTMLDivElement>) => { if (gesture.current?.pointerId === event.pointerId) abort(); };
  const keyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.ctrlKey || event.metaKey) return;
    const key = event.code === "Comma" ? (event.shiftKey ? "<" : ",") : event.code === "Period" ? (event.shiftKey ? ">" : ".") : event.key;
    const modifiers = { shift: event.shiftKey, alt: event.altKey };
    const handled = () => { event.preventDefault(); event.stopPropagation(); };
    const now = latest.current, subject = subjects[0];
    if (key === "Escape") {
      const idle = tool === "transformCrop" ? !gesture.current && JSON.stringify(now.crop) === JSON.stringify(bounds) : (!now.state || isIdentity(now.state)) && focus === 0 && !gesture.current && !queuedMove.current;
      tabReleased.current = true;
      if (idle) return;
      handled(); cancel(); setAnnouncement(text.cancelled);
      return;
    }
    if (key === "Enter" && tool === "transformMove") {
      handled();
      const area = container.current?.getBoundingClientRect();
      const ids = area && !event.repeat ? pickedSelection(selectedIds, pick([area.width / 2, area.height / 2]), event.shiftKey) : null;
      if (ids) select(ids);
      return;
    }
    if (key === "Enter") { handled(); if (!event.repeat && !gesture.current) commit(); return; }
    if (tool === "transformCrop") {
      const next = now.crop && cropKeyStep(now.crop, key, modifiers);
      if (next) { handled(); change({ crop: next }); setAnnouncement(`${text.transformCrop}: ${next.x}, ${next.y}, ${next.width} × ${next.height}`); }
      return;
    }
    if (!subject || !now.state) return;
    if (tool === "transformMove") {
      const step = ARROWS[key];
      if (!step) return;
      handled();
      const amount = event.shiftKey ? 10 : 1;
      offset(subject, step[0] * amount + 0, step[1] * amount + 0);
      return;
    }
    if (key === "Tab") {
      if (tabReleased.current) return;
      handled();
      const next = cycleFocus(focus, event.shiftKey);
      setFocus(next); setAnnouncement(focusName(locale, next));
      return;
    }
    const next = keyStep(subject.frame, now.state, focus, key, modifiers);
    if (next) { handled(); tabReleased.current = false; change({ state: next, committed: false }); setAnnouncement(describe(locale, subject.frame, next)); }
  };

  return <>
    <canvas ref={overlay} aria-hidden="true" data-paint2d-transform-preview="" className="pointer-events-none absolute inset-0 z-30" />
    <div tabIndex={0} role="application" aria-label={text[tool]} aria-description={text.keys[tool]} data-paint2d-transform={tool} {...sharedBorderlessBoxProps} className="absolute inset-0 z-30 touch-none outline-none"
      onPointerDown={down} onPointerMove={move} onPointerUp={up} onPointerCancel={abortPointer} onLostPointerCapture={abortPointer} onWheel={onWheel} onKeyDown={keyDown} />
    <p role="status" aria-live="polite" className="sr-only">{announcement}</p>
    {(tool === "transformFree" ? !!subjects[0] : tool === "transformCrop" && !current.committed && !!current.crop) && (
      <SharedBorderRow overlay="chip" className="absolute bottom-2 right-2 z-40 text-sm">
        {tool === "transformFree" && <>
          <button data-shared-border-cell="" type="button" className="px-single" onClick={() => flip("h")}>{text.flipHorizontal}</button>
          <button data-shared-border-cell="" type="button" className="px-single" onClick={() => flip("v")}>{text.flipVertical}</button>
        </>}
        {!current.committed && (tool === "transformCrop" || moved) && <>
          <button data-shared-border-cell="" type="button" className="px-single" onClick={commit}>{text.apply}</button>
          <button data-shared-border-cell="" type="button" className="px-single" onClick={cancel}>{text.cancel}</button>
        </>}
      </SharedBorderRow>
    )}
  </>;
}
