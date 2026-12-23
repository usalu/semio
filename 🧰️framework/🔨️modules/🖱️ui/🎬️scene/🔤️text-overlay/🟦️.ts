/** 🔤️ Renderer-neutral in-place text editing over a canvas: where the field sits, how it looks and what it reports. */
export type TextOverlayAlign = "start" | "center" | "end";
export type TextOverlayEscape = "commit" | "cancel";
export interface TextOverlayStyle {
  readonly fontFamily: string;
  readonly fontSize: number;
  readonly lineHeight: number;
  readonly letterSpacing: number;
  readonly color: readonly [number, number, number, number];
  readonly align: TextOverlayAlign;
  readonly italic?: boolean;
}
export interface TextOverlayActions { readonly input: string; readonly commit: string; readonly cancel: string }
/** 📍️ One caret position of a laid-out line: the UTF-16 offset in the value and `x`, its arc length along the line. `frame` `[x, y, tx, ty]` places it on a curved baseline: the caret's top end and the unit tangent there. */
export interface TextOverlayStop { readonly offset: number; readonly x: number; readonly frame?: readonly [number, number, number, number] }
/** 🧵️ One line as the engine breaks it: its local box and its caret stops in value order. */
export interface TextOverlayLine { readonly top: number; readonly height: number; readonly stops: readonly TextOverlayStop[] }
export * from "./📍️caret/🟦️.ts";
/** 📝️ One edit session: `transform` maps the field's local frame (x at the text anchor, y at the block top) into world space. */
export interface TextOverlay {
  readonly id: string;
  readonly value: string;
  readonly transform: readonly [number, number, number, number, number, number];
  readonly width?: number;
  readonly style: TextOverlayStyle;
  readonly label: string;
  readonly escape?: TextOverlayEscape;
  readonly closing?: boolean;
  readonly lines?: readonly TextOverlayLine[];
  readonly limit?: number;
  readonly actions: TextOverlayActions;
}
/** 📤️ What a host sends back; `value` is absent only on cancel. */
export interface TextOverlayEvent { readonly action: string; readonly id: string; readonly value?: string; readonly refused?: boolean }

/** 📏️ Whether the field may hold `value`: `limit` counts its UTF-8 bytes. */
export function textOverlayAdmits(limit: number | undefined, value: string): boolean {
  return limit === undefined || new TextEncoder().encode(value).length <= limit;
}

const record = (value: unknown): value is Record<string, unknown> => value !== null && typeof value === "object" && !Array.isArray(value);
const numbers = (value: unknown, length: number): boolean => Array.isArray(value) && value.length === length && value.every(Number.isFinite);

/** 🚪️ Admits one published overlay, `null` for anything that is not exactly one. */
export function parseTextOverlay(value: unknown): TextOverlay | null {
  if (!record(value) || !record(value.style) || !record(value.actions)) return null;
  const style = value.style, actions = value.actions;
  const text = [value.id, value.value, value.label, style.fontFamily, actions.input, actions.commit, actions.cancel];
  if (!text.every((entry) => typeof entry === "string") || !numbers(value.transform, 6) || !numbers(style.color, 4)) return null;
  if (![style.fontSize, style.lineHeight, style.letterSpacing].every(Number.isFinite) || !["start", "center", "end"].includes(style.align as string)) return null;
  if (style.italic !== undefined && typeof style.italic !== "boolean") return null;
  if (value.width !== undefined && !Number.isFinite(value.width)) return null;
  if (value.escape !== undefined && value.escape !== "commit" && value.escape !== "cancel") return null;
  const line = (entry: unknown): boolean => record(entry) && Number.isFinite(entry.top) && Number.isFinite(entry.height) && Array.isArray(entry.stops) && entry.stops.every((stop) => record(stop) && Number.isInteger(stop.offset) && Number.isFinite(stop.x) && (stop.frame === undefined || numbers(stop.frame, 4)));
  if (value.limit !== undefined && !(Number.isInteger(value.limit) && (value.limit as number) > 0)) return null;
  if (value.lines !== undefined && !(Array.isArray(value.lines) && value.lines.every(line))) return null;
  return value as unknown as TextOverlay;
}

/** 📐️ The column-major affine from the field's local CSS pixels to viewport CSS pixels under a centred camera. */
export function textOverlayPlacement(overlay: TextOverlay, camera: { readonly x: number; readonly y: number; readonly zoom: number }, viewport: { readonly width: number; readonly height: number }): [number, number, number, number, number, number] {
  const [a, b, c, d, e, f] = overlay.transform;
  const { x, y, zoom } = camera;
  return [zoom * a, zoom * b, zoom * c, zoom * d, zoom * (e - x) + viewport.width / 2, zoom * (f - y) + viewport.height / 2];
}

/** 🧷️ The host-independent lifecycle of one overlay: a session commits exactly once and a closed id never reopens. */
export class TextOverlaySession {
  private open: { overlay: TextOverlay; value: string; sent: string } | null = null;
  private closed: string | null = null;

  get overlay(): TextOverlay | null { return this.open?.overlay ?? null; }
  get value(): string | null { return this.open?.value ?? null; }

  /** 🔄️ Adopts the latest published overlay. Echoed values of the open session are ignored so native undo and composition survive. */
  sync(published: TextOverlay | null): TextOverlayEvent[] {
    const events: TextOverlayEvent[] = [];
    if (this.open && published?.id !== this.open.overlay.id) events.push(...this.commit());
    if (!published) {
      this.closed = null;
      return events;
    }
    if (this.closed === published.id) return events;
    if (this.open) this.open.overlay = published;
    else this.open = { overlay: published, value: published.value, sent: published.value };
    if (published.closing) events.push(...this.commit());
    return events;
  }

  /** ⌨️ Records the field's value, composed text included, so the engine can lay it out as it is typed. */
  input(value: string): TextOverlayEvent[] {
    const open = this.open;
    if (!open) return [];
    if (!textOverlayAdmits(open.overlay.limit, value)) return this.refuse();
    open.value = value;
    if (value === open.sent) return [];
    open.sent = value;
    return [{ action: open.overlay.actions.input, id: open.overlay.id, value }];
  }

  /** 🚫️ Tells the application that typed or pasted text did not fit, with the value that stays. */
  refuse(): TextOverlayEvent[] {
    const open = this.open;
    return open ? [{ action: open.overlay.actions.input, id: open.overlay.id, value: open.value, refused: true }] : [];
  }

  commit(): TextOverlayEvent[] {
    const open = this.open;
    if (!open) return [];
    this.open = null;
    this.closed = open.overlay.id;
    return [{ action: open.overlay.actions.commit, id: open.overlay.id, value: open.value }];
  }

  cancel(): TextOverlayEvent[] {
    const open = this.open;
    if (!open) return [];
    this.open = null;
    this.closed = open.overlay.id;
    return [{ action: open.overlay.actions.cancel, id: open.overlay.id }];
  }

  escape(): TextOverlayEvent[] {
    return this.open?.overlay.escape === "cancel" ? this.cancel() : this.commit();
  }
}
