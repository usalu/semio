/** 🆕️ The TypeScript twin of the new-drawing command: the `create` write a typed size asks the host for, and what the
 * answer means.
 * @see ./🧬️schema/🔣️.json */
import { ARTBOARD_EDGE_MINIMUM, ARTBOARD_PRESETS } from "../../../🧬️schema/🧮️geometry/🖼️artboards/🟦️.ts";

export type NewDrawing = Readonly<{ preset: string; width: number; height: number; name: string }>;
export type NewDrawingOutcome = Readonly<{ dialog: "newDrawing" }> | Readonly<{ fault: string }> | Readonly<{ request: Record<string, unknown> }>;

const EDGE_MAXIMUM = 1_000_000;
const NAME_MAXIMUM_BYTES = 256;

/** 📨️ The one `create` write for the typed size and name, or the dialog, or why the input cannot be taken. */
export function newDrawingRequest({ preset, width, height, name }: NewDrawing, mutationId: string): NewDrawingOutcome {
  if (preset === "") return { dialog: "newDrawing" };
  const size = ARTBOARD_PRESETS.find((row) => row.id === preset) ?? (preset === "custom" ? { width, height } : undefined);
  if (!size || ![size.width, size.height].every((edge) => edge >= ARTBOARD_EDGE_MINIMUM && edge <= EDGE_MAXIMUM)) return { fault: "drawing.new.size-invalid" };
  const typed = name.trim();
  if (new TextEncoder().encode(typed).byteLength > NAME_MAXIMUM_BYTES || /[\u0000-\u001f\u007f]/u.test(typed)) return { fault: "drawing.new.name-invalid" };
  const write = { op: "create", mutationId, kind: "s.draw.drawing", name: typed || `${size.width} × ${size.height}`, inputs: { artboard: { width: size.width, height: size.height } } };
  return { request: { requestId: mutationId, responseAction: "newDrawingAnswer", op: "write", writes: [write] } };
}

/** 📂️ The kept document to open, or the notice to show. */
export function newDrawingCreated(ok: boolean, value: unknown, code: string): Readonly<{ open: string }> | Readonly<{ fault: string }> {
  if (!ok) return { fault: code === "unavailable" || code === "capability" ? "drawing.new.not-available" : "drawing.new.failed" };
  const row = (Array.isArray(value) ? value[0] : undefined) as { artifactId?: string; code?: string; reason?: string } | undefined;
  if (row?.code === "cancelled") return { fault: "drawing.new.cancelled" };
  if (row?.code !== undefined) return { fault: row.reason === "no-data-folder" ? "drawing.new.no-data-folder" : "drawing.new.failed" };
  return row?.artifactId === undefined ? { fault: "drawing.new.failed" } : { open: row.artifactId };
}
