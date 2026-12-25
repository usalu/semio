/** 🔤️ A text edited where it stands: the window's entry line at the spot the scene names (`textEntry` on a meta layer; a canvas draft text editor publishes `textEdit` instead), speaking the same `engagementInput`, `engagementSubmit` and `canvasEscape`. */
import { memo, useCallback, useLayoutEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { canvas2dLayerRecords } from "@semio-tech/framework";
import { worldToScreenLogical, type ObservedCameraRefV1 } from "../📷️camera-math/🟦️.ts";

export type CanvasTextEditV1 = Readonly<{ x: number; y: number; text: string; multiline: boolean; name: string }>;

/** 🔎️ The text edit the layers ask for, `null` when none. */
export function canvasTextEditV1(layersJson: string | undefined): CanvasTextEditV1 | null {
  if (!layersJson) return null;
  const records = canvas2dLayerRecords(layersJson) as readonly { readonly role?: string; readonly textEntry?: CanvasTextEditV1 }[];
  const edit = records.find((record) => record.role === "meta" && record.textEntry)?.textEntry;
  return edit && Number.isFinite(edit.x) && Number.isFinite(edit.y) && typeof edit.text === "string" ? edit : null;
}

/** 🔍️ How far the field's 14 px text follows the zoom, relative to the zoom it opened at: 12 px to 28 px. */
export const CANVAS_TEXT_EDIT_SCALE = { min: 12 / 14, max: 2 } as const;

/** 📍️ Where the field's centre goes for an anchor at `at`: kept inside the drawing, and `outside` once the field at its anchor would miss the drawing entirely. */
export function canvasTextEditPlacementV1(at: Readonly<{ x: number; y: number }>, box: Readonly<{ width: number; height: number }>, view: Readonly<{ width: number; height: number }>): Readonly<{ x: number; y: number; outside: boolean }> {
  const inside = (centre: number, half: number, length: number) => (half * 2 >= length ? length / 2 : Math.min(length - half, Math.max(half, centre)));
  return {
    x: inside(at.x, box.width / 2, view.width),
    y: inside(at.y, box.height / 2, view.height),
    outside: at.x + box.width / 2 <= 0 || at.x - box.width / 2 >= view.width || at.y + box.height / 2 <= 0 || at.y - box.height / 2 >= view.height,
  };
}

/** ✍️ The field itself: opens focused with the text selected, Enter submits, Shift+Enter breaks a multiline text, Escape cancels. It moves with the camera by transform alone; wheel and the other mouse buttons over it still drive the drawing; closing it returns focus there. */
export const CanvasTextEditV1Field = memo(function CanvasTextEditV1Field({ edit, camera, surface, onAction }: Readonly<{ edit: CanvasTextEditV1; camera: ObservedCameraRefV1; surface: { readonly current: HTMLElement | null }; onAction: (action: "engagementInput" | "engagementSubmit" | "canvasEscape", args?: { readonly value: string }) => void }>) {
  const [value, setValue] = useState(edit.text);
  const field = useRef<HTMLTextAreaElement>(null);
  const view = useRef({ width: 0, height: 0 });
  const [openedZoom] = useState(() => camera.current.zoom || 1);
  const place = useCallback(() => {
    const element = field.current;
    if (!element || !view.current.width) return;
    const scale = Math.min(CANVAS_TEXT_EDIT_SCALE.max, Math.max(CANVAS_TEXT_EDIT_SCALE.min, (camera.current.zoom || 1) / openedZoom));
    const at = worldToScreenLogical(edit.x, edit.y, camera.current, view.current.width, view.current.height);
    const placement = canvasTextEditPlacementV1(at, { width: element.offsetWidth * scale, height: element.offsetHeight * scale }, view.current);
    element.style.transform = `translate(${placement.x}px, ${placement.y}px) translate(-50%, -50%) scale(${scale})`;
    element.style.opacity = placement.outside ? "0" : "1";
    element.style.pointerEvents = placement.outside ? "none" : "auto";
  }, [camera, edit.x, edit.y, openedZoom]);
  useLayoutEffect(() => {
    const host = surface.current;
    const measure = () => {
      const rect = host?.getBoundingClientRect();
      if (rect) view.current = { width: rect.width, height: rect.height };
      place();
    };
    measure();
    const resized = host && typeof ResizeObserver !== "undefined" ? new ResizeObserver(measure) : null;
    if (host) resized?.observe(host);
    const release = camera.subscribe(place);
    return () => {
      release();
      resized?.disconnect();
    };
  }, [camera, place, surface]);
  useLayoutEffect(place, [place, value]);
  useLayoutEffect(() => {
    const element = field.current!;
    const host = surface.current;
    const forward = (event: Event) => {
      event.preventDefault();
      host?.querySelector("canvas")?.dispatchEvent(new (event.constructor as typeof Event)(event.type, event));
    };
    const pointer = (event: PointerEvent) => {
      if (event.button === 0) return;
      event.stopPropagation();
      forward(event);
    };
    const keepFocus = (event: MouseEvent) => {
      if (event.button !== 0) event.preventDefault();
    };
    element.addEventListener("wheel", forward, { passive: false });
    element.addEventListener("pointerdown", pointer);
    host?.addEventListener("mousedown", keepFocus, true);
    element.focus({ preventScroll: true });
    element.select();
    return () => {
      element.removeEventListener("wheel", forward);
      element.removeEventListener("pointerdown", pointer);
      host?.removeEventListener("mousedown", keepFocus, true);
      if (element.ownerDocument.activeElement === element) host?.focus({ preventScroll: true });
    };
  }, [surface]);
  const lines = edit.multiline ? value.split("\n") : [value];
  return (
    <textarea
      ref={field}
      data-text-edit=""
      aria-label={edit.name}
      aria-multiline={edit.multiline}
      className="absolute left-0 top-0 z-40 resize-none overflow-hidden rounded-sm border bg-background px-2 py-1 text-center text-sm text-foreground"
      rows={lines.length}
      cols={Math.max(8, ...lines.map((line) => line.length + 1))}
      wrap="off"
      value={value}
      onChange={(event) => {
        const next = edit.multiline ? event.target.value : event.target.value.replace(/\n/gu, " ");
        setValue(next);
        onAction("engagementInput", { value: next });
      }}
      onKeyDown={(event) => {
        if (event.nativeEvent.isComposing) return;
        if (event.key === "Escape") onAction("canvasEscape");
        else if (event.key === "Enter" && !(edit.multiline && event.shiftKey)) onAction("engagementSubmit", { value });
        else return event.stopPropagation();
        event.preventDefault();
        event.stopPropagation();
      }}
      onPointerDown={(event) => event.stopPropagation()}
      onContextMenu={(event) => event.stopPropagation()}
    />
  );
});
