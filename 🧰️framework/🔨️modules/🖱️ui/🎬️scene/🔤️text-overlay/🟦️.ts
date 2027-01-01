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
  readonly bold?: boolean;
}
/** 🎹️ One mod chord of a live field: the key pressed with the platform modifier and the action it sends. */
export interface TextOverlayChord { readonly key: string; readonly action: string }
export interface TextOverlayActions { readonly input: string; readonly commit: string; readonly cancel: string; readonly chords?: readonly TextOverlayChord[] }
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
  /** ⌨️ Every input is one typed edit of a typing run named by `id`, and events carry the selection. */
  readonly live?: boolean;
  /** 🔁️ A new revision says the application changed `value` itself; the host adopts it and carries its selection across. */
  readonly revision?: number;
  readonly actions: TextOverlayActions;
}
/** 📤️ What a host sends back; `value` is absent only on cancel. */
export interface TextOverlayEvent { readonly action: string; readonly id: string; readonly value?: string; readonly refused?: boolean; readonly typing?: string; readonly selection?: readonly [number, number]; readonly revision?: number }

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
  if (style.bold !== undefined && typeof style.bold !== "boolean") return null;
  if (value.width !== undefined && !Number.isFinite(value.width)) return null;
  if (value.escape !== undefined && value.escape !== "commit" && value.escape !== "cancel") return null;
  const line = (entry: unknown): boolean => record(entry) && Number.isFinite(entry.top) && Number.isFinite(entry.height) && Array.isArray(entry.stops) && entry.stops.every((stop) => record(stop) && Number.isInteger(stop.offset) && Number.isFinite(stop.x) && (stop.frame === undefined || numbers(stop.frame, 4)));
  if (value.limit !== undefined && !(Number.isInteger(value.limit) && (value.limit as number) > 0)) return null;
  if (value.live !== undefined && typeof value.live !== "boolean") return null;
  if (value.revision !== undefined && !(Number.isInteger(value.revision) && (value.revision as number) >= 0)) return null;
  if (value.lines !== undefined && !(Array.isArray(value.lines) && value.lines.every(line))) return null;
  if (actions.chords !== undefined && !(Array.isArray(actions.chords) && actions.chords.every((chord) => record(chord) && typeof chord.key === "string" && typeof chord.action === "string"))) return null;
  return value as unknown as TextOverlay;
}

/** 📐️ The column-major affine from the field's local CSS pixels to viewport CSS pixels under a centred camera. */
export function textOverlayPlacement(overlay: TextOverlay, camera: { readonly x: number; readonly y: number; readonly zoom: number }, viewport: { readonly width: number; readonly height: number }): [number, number, number, number, number, number] {
  const [a, b, c, d, e, f] = overlay.transform;
  const { x, y, zoom } = camera;
  return [zoom * a, zoom * b, zoom * c, zoom * d, zoom * (e - x) + viewport.width / 2, zoom * (f - y) + viewport.height / 2];
}

/** 🚚️ Where a UTF-16 offset of `before` lands in `after`: kept ahead of the change, shifted behind it, else the change's end. */
export function textOverlayCarry(before: string, after: string, offset: number): number {
  const limit = Math.min(before.length, after.length);
  let prefix = 0, suffix = 0;
  while (prefix < limit && before[prefix] === after[prefix]) prefix += 1;
  while (suffix < limit - prefix && before[before.length - 1 - suffix] === after[after.length - 1 - suffix]) suffix += 1;
  const at = Math.min(offset, before.length);
  return at <= prefix ? at : at >= before.length - suffix ? at + after.length - before.length : after.length - suffix;
}

/** 🧷️ The host-independent lifecycle of one overlay: a session commits exactly once and a closed id never reopens. */
export class TextOverlaySession {
  private open: { overlay: TextOverlay; value: string; sent: string } | null = null;
  private closed: string | null = null;
  private selected: readonly [number, number] = [0, 0];

  get overlay(): TextOverlay | null { return this.open?.overlay ?? null; }
  get value(): string | null { return this.open?.value ?? null; }
  /** 🔦️ `[anchor, head]` of the open field in UTF-16 code units. */
  get selection(): readonly [number, number] { return this.selected; }

  /** 🔦️ Records the field's selection, which the events of a live overlay carry. */
  select(anchor: number, head: number): void { this.selected = [anchor, head]; }

  private event(overlay: TextOverlay, action: string, value: string | undefined, extra: Readonly<{ refused?: boolean; typed?: boolean; selection?: boolean }> = {}): TextOverlayEvent {
    return {
      action,
      id: overlay.id,
      ...(value === undefined ? {} : { value }),
      ...(extra.refused ? { refused: true } : {}),
      ...(extra.typed && overlay.live ? { typing: overlay.id } : {}),
      ...(extra.selection !== false && overlay.live ? { selection: this.selected } : {}),
      ...(overlay.revision ? { revision: overlay.revision } : {}),
    };
  }

  /** 🔄️ Adopts the latest overlay. A displaced editor still waiting for its input handoff never commits. */
  sync(published: TextOverlay | null, awaitingHandoff?: string): TextOverlayEvent[] {
    const events: TextOverlayEvent[] = [];
    if (this.open && published?.id !== this.open.overlay.id) {
      if (this.open.overlay.id === awaitingHandoff) this.open = null;
      else events.push(...this.commit());
    }
    if (!published) {
      this.closed = null;
      return events;
    }
    if (this.closed === published.id) return events;
    const open = this.open;
    if (!open) {
      this.selected = [published.live ? published.value.length : 0, published.value.length];
      this.open = { overlay: published, value: published.value, sent: published.value };
    } else {
      if ((open.overlay.revision ?? 0) !== (published.revision ?? 0)) {
        const [anchor, head] = this.selected;
        this.selected = [textOverlayCarry(open.value, published.value, anchor), textOverlayCarry(open.value, published.value, head)];
        open.value = open.sent = published.value;
      }
      open.overlay = published;
    }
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
    return [this.event(open.overlay, open.overlay.actions.input, value, { typed: true })];
  }

  /** 🚫️ Tells the application that typed or pasted text did not fit, with the value that stays. */
  refuse(): TextOverlayEvent[] {
    const open = this.open;
    return open ? [this.event(open.overlay, open.overlay.actions.input, open.value, { refused: true })] : [];
  }

  /** 🎹️ The events of the mod chord `key` while a live field holds it, none when the key stays with the field. It names no typing run, so the application settles the run before it acts, and the session stays open. */
  chord(key: string): TextOverlayEvent[] {
    const open = this.open;
    const chord = open?.overlay.live ? open.overlay.actions.chords?.find((row) => row.key === key.toLowerCase()) : undefined;
    return open && chord ? [this.event(open.overlay, chord.action, open.value)] : [];
  }

  commit(): TextOverlayEvent[] {
    const open = this.open;
    if (!open) return [];
    this.open = null;
    this.closed = open.overlay.id;
    return [this.event(open.overlay, open.overlay.actions.commit, open.value)];
  }

  cancel(): TextOverlayEvent[] {
    const open = this.open;
    if (!open) return [];
    this.open = null;
    this.closed = open.overlay.id;
    return [this.event(open.overlay, open.overlay.actions.cancel, undefined, { selection: false })];
  }

  escape(): TextOverlayEvent[] {
    return this.open?.overlay.escape === "cancel" ? this.cancel() : this.commit();
  }
}
