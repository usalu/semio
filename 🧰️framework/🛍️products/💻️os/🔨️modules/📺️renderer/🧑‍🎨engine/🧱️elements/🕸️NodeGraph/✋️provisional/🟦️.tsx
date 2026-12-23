/** ✋️ The mark of a value that rests on a held control, shaped for each zoom level and never carried by colour alone: a dashed frame around the value where values are written, a dashed rule under the title where only titles are, a dot where nothing is written. One polite announcement per hold names the state.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}.
 */

import * as React from "../../⚛️react-port/🟦️.ts";
import { type CanvasLabelFrame } from "../🔤️canvas-labels/🟦️.ts";

export type ProvisionalMark = { readonly key: string; readonly shape: "frame" | "rule" | "dot"; readonly left: number; readonly top: number; readonly width: number; readonly height: number };

const DOT = 8;
const PAD = 2;

function parseObject(json: string | null | undefined): Record<string, unknown> {
  try {
    const value = json ? (JSON.parse(json) as unknown) : null;
    return value && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : {};
  } catch {
    return {};
  }
}

/** 🫳️ The nodes the scene names as resting on a held value. */
export function provisionalNodes(capabilitiesJson: string | null | undefined): readonly string[] {
  const ids = (parseObject(capabilitiesJson).evaluation as { provisional?: unknown } | undefined)?.provisional;
  return Array.isArray(ids) ? ids.filter((id): id is string => typeof id === "string") : [];
}

/** 📍️ Where each node's mark sits on the surface: the most detailed thing written for the node decides its shape. */
export function provisionalMarks(ids: readonly string[], frame: CanvasLabelFrame, size: { readonly w: number; readonly h: number }, hostSnapshotJson: string | null | undefined): readonly ProvisionalMark[] {
  const layout = (parseObject(hostSnapshotJson).layout ?? {}) as Record<string, { x?: number; y?: number }>;
  const { camera } = frame;
  const screen = (x: number, y: number) => ({ x: (x - camera.x) * camera.zoom + size.w / 2, y: (y - camera.y) * camera.zoom + size.h / 2 });
  const boxes = (id: string, role: "value" | "title") =>
    frame.labels
      .filter((row) => row.id === id && row.role === role && !row.ghost && row.opacity >= 0.5)
      .map((row) => {
        const anchor = screen(row.x, row.y);
        return { key: row.key, left: row.align === "left" ? anchor.x : row.align === "center" ? anchor.x - row.w / 2 : anchor.x - row.w, top: anchor.y - row.h / 2, width: row.w, height: row.h };
      });
  return ids.flatMap((id): ProvisionalMark[] => {
    const values = boxes(id, "value");
    if (values.length > 0) return values.map((box) => ({ key: box.key, shape: "frame", left: box.left - PAD, top: box.top - PAD, width: box.width + 2 * PAD, height: box.height + 2 * PAD }));
    const [title] = boxes(id, "title");
    if (title) return [{ key: title.key, shape: "rule", left: title.left, top: title.top + title.height, width: title.width, height: 0 }];
    const at = layout[id];
    if (typeof at?.x !== "number" || typeof at.y !== "number") return [];
    const anchor = screen(at.x, at.y);
    return [{ key: id, shape: "dot", left: anchor.x - DOT / 2, top: anchor.y - DOT / 2, width: DOT, height: DOT }];
  });
}

const SHAPES: Record<ProvisionalMark["shape"], string> = { frame: "rounded-sm border border-dashed border-foreground", rule: "border-t border-dashed border-foreground", dot: "rounded-full bg-foreground ring-2 ring-background" };

export function GraphProvisionalMarks({ ids, marks, label }: { readonly ids: readonly string[]; readonly marks: readonly ProvisionalMark[]; readonly label: string }) {
  return (
    <>
      {marks.map((mark) => (
        <span key={`${mark.shape}:${mark.key}`} aria-hidden="true" data-provisional-mark={mark.shape} className={`pointer-events-none absolute z-30 ${SHAPES[mark.shape]}`} style={{ left: mark.left, top: mark.top, width: mark.width, height: mark.height }} />
      ))}
      <span role="status" aria-live="polite" className="sr-only">
        {ids.length > 0 ? label : ""}
      </span>
    </>
  );
}
