/** 📏️ The ruler guides of one canvas session: the guides the app publishes on the meta record, their drags, numeric entry and paint. */
import { documentToScreen, screenToDocument, visibleBounds, type RotatedCamera, type ViewPoint } from "../../../../../../../../../🔨️modules/🖼️canvas/📷️camera/🔄️rotation/🟦️.ts";
import { canvasGuideAtV1, canvasGuideEnterV1, canvasGuideEntryV1, canvasGuideMoveV1, canvasGuidePressV1, canvasGuideReleaseV1, type CanvasGuideCommandV1, type CanvasGuideDragV1, type CanvasGuideEntryV1, type CanvasGuidePointerV1, type CanvasGuideSceneV1, type CanvasGuideV1 } from "../✋️drag/🟦️.ts";

/** 📏️ The `rulerGuides` field of the meta record. */
export type CanvasGuideRecordV1 = { readonly visible: boolean; readonly locked: boolean; readonly fieldLabel: string; readonly items: readonly CanvasGuideV1[] };
/** 🖼️ What the host knows about the canvas while a guide gesture runs. */
export type CanvasGuideViewV1 = { readonly camera: RotatedCamera; readonly size: ViewPoint; readonly insets: { readonly top: number; readonly left: number }; readonly rulers: boolean; readonly utility: string };
export type CanvasGuideDispatchV1 = (action: string, args: Record<string, unknown>) => unknown;

/** 🎨️ The colour of a guide outside forced colours. */
export const CANVAS_GUIDE_INK = "#00a8e8";

/** ✋️ One canvas session's guides; every gesture ends in one app command. */
export class CanvasGuideSessionV1 {
  private record: CanvasGuideRecordV1 | null = null;
  private signature = "";
  private drag: CanvasGuideDragV1 | null = null;
  private pending: CanvasGuideDragV1 | null = null;
  private field: HTMLInputElement | null = null;

  private readonly dispatch: CanvasGuideDispatchV1;
  private readonly repaint: () => void;

  constructor(dispatch: CanvasGuideDispatchV1, repaint: () => void) {
    this.dispatch = dispatch;
    this.repaint = repaint;
  }

  get dragging(): boolean {
    return this.drag !== null;
  }

  read(record: CanvasGuideRecordV1 | undefined): void {
    const signature = record ? JSON.stringify(record.items) : "";
    if (signature !== this.signature) this.pending = null;
    this.signature = signature;
    this.record = record ?? null;
  }

  press(pointer: CanvasGuidePointerV1, view: CanvasGuideViewV1): boolean {
    if (!this.record) return false;
    this.close();
    this.pending = null;
    this.drag = canvasGuidePressV1(this.local(pointer, view), this.scene(view));
    if (this.drag) this.repaint();
    return this.drag !== null;
  }

  move(pointer: CanvasGuidePointerV1, view: CanvasGuideViewV1): boolean {
    if (!this.drag) return false;
    this.drag = canvasGuideMoveV1(this.drag, this.local(pointer, view), this.scene(view));
    this.repaint();
    return true;
  }

  release(): boolean {
    const drag = this.drag;
    if (!drag) return false;
    this.drag = null;
    const command = canvasGuideReleaseV1(drag);
    if (command) {
      this.pending = drag;
      this.send(command);
    }
    this.repaint();
    return true;
  }

  cancel(): boolean {
    if (!this.drag) return false;
    this.drag = null;
    this.repaint();
    return true;
  }

  cursor(point: { readonly x: number; readonly y: number }, view: CanvasGuideViewV1): "ew-resize" | "ns-resize" | "" {
    if (!this.record) return "";
    const axis = this.drag?.axis ?? canvasGuideAtV1(this.local(point, view), this.scene(view))?.axis;
    return axis === "x" ? "ew-resize" : axis === "y" ? "ns-resize" : "";
  }

  entry(point: { readonly x: number; readonly y: number }, view: CanvasGuideViewV1): CanvasGuideEntryV1 | null {
    return this.record ? canvasGuideEntryV1(this.local(point, view), this.scene(view)) : null;
  }

  submit(entry: CanvasGuideEntryV1, text: string): boolean {
    const command = canvasGuideEnterV1(entry, text);
    if (command) this.send(command);
    return command !== null;
  }

  open(entry: CanvasGuideEntryV1, at: { readonly x: number; readonly y: number }): void {
    this.close();
    const field = document.createElement("input");
    field.type = "text";
    field.inputMode = "decimal";
    field.value = String(entry.value);
    field.setAttribute("aria-label", this.record?.fieldLabel ?? "");
    Object.assign(field.style, { position: "fixed", left: `${at.x}px`, top: `${at.y}px`, width: "7em", zIndex: "1000", font: "12px system-ui", background: "Canvas", color: "CanvasText", border: "1px solid CanvasText" });
    field.addEventListener("keydown", (event) => {
      event.stopPropagation();
      if (event.key === "Enter") this.submit(entry, field.value);
      if (event.key === "Enter" || event.key === "Escape") this.close();
    });
    field.addEventListener("blur", () => this.close());
    this.field = field;
    document.body.append(field);
    field.select();
    field.focus();
  }

  close(): void {
    const field = this.field;
    this.field = null;
    field?.remove();
  }

  /** 🖌️ Paints in document space, under the view transform of the canvas. */
  paint(ctx: CanvasRenderingContext2D, camera: RotatedCamera, size: ViewPoint, ink: string): void {
    if (!this.record) return;
    const open = this.drag ?? this.pending;
    const lines: { readonly axis: "x" | "y"; readonly position: number; readonly faint: boolean }[] = this.record.visible
      ? this.record.items.filter((guide) => guide.id !== open?.source?.id).map((guide) => ({ axis: guide.axis, position: guide.position, faint: false }))
      : [];
    if (open) lines.push({ axis: open.axis, position: open.position, faint: open.discard });
    const bounds = visibleBounds(camera, size);
    ctx.save();
    ctx.strokeStyle = ink;
    ctx.lineWidth = 1 / camera.zoom;
    for (const line of lines) {
      ctx.globalAlpha = line.faint ? 0.35 : 1;
      ctx.beginPath();
      if (line.axis === "x") {
        ctx.moveTo(line.position, bounds.y);
        ctx.lineTo(line.position, bounds.y + bounds.height);
      } else {
        ctx.moveTo(bounds.x, line.position);
        ctx.lineTo(bounds.x + bounds.width, line.position);
      }
      ctx.stroke();
    }
    ctx.restore();
  }

  private send(command: CanvasGuideCommandV1): void {
    const hidden = command.action === "addGuide" && this.record?.visible === false;
    void Promise.resolve(this.dispatch(command.action, command.args)).finally(() => {
      this.pending = null;
      this.repaint();
    });
    if (hidden) void this.dispatch("setGuidesVisible", { pressed: true });
  }

  private scene(view: CanvasGuideViewV1): CanvasGuideSceneV1 {
    const { x, y, zoom } = view.camera;
    return { camera: { x, y, zoom }, width: view.size[0], height: view.size[1], insets: view.insets, rulers: view.rulers, visible: this.record?.visible ?? false, viewLocked: (this.record?.locked ?? true) || !view.utility.startsWith("select"), guides: this.record?.items ?? [] };
  }

  private local<T extends { readonly x: number; readonly y: number }>(point: T, view: CanvasGuideViewV1): T {
    if (view.camera.degrees === 0) return point;
    const [x, y] = documentToScreen({ ...view.camera, degrees: 0 }, view.size, screenToDocument(view.camera, view.size, [point.x, point.y]));
    return { ...point, x, y };
  }
}
