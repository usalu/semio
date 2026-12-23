/** 🗒️ Comments and frames of a flow canvas: what the scene publishes, where each is drawn at a zoom level, what a gesture moves with it, and which edit rows change it.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}. The data is the `annotations` array of the scene's capabilities, contract `s.flow.annotations`.
 */

export const ANNOTATION_COLORS = ["neutral", "red", "orange", "yellow", "green", "blue", "purple"] as const;
export type AnnotationColor = (typeof ANNOTATION_COLORS)[number];
/** 🎨️ Each hue keeps 3:1 against the light and the dark canvas, so a border reads in both. */
export const ANNOTATION_HUES: Readonly<Record<AnnotationColor, string>> = { neutral: "#7a7a7a", red: "#d1343b", orange: "#b45f06", yellow: "#8a7300", green: "#2e8540", blue: "#2f6fd0", purple: "#8a4fc4" };
export const ANNOTATION_TINT = 0.14;
export type AnnotationKind = "canvasComment" | "canvasFrame";
export type Annotation = { readonly id: string; readonly kind: AnnotationKind; readonly x: number; readonly y: number; readonly width: number; readonly height: number; readonly text: string; readonly color: AnnotationColor };
export type Box = { readonly id: string; readonly left: number; readonly top: number; readonly width: number; readonly height: number };
export type Camera = { readonly x: number; readonly y: number; readonly zoom: number };
export type Size = { readonly w: number; readonly h: number };
export type Rect = Omit<Box, "id">;
export type AnnotationLevel = "far" | "middle" | "near";
export type AnnotationLook = { readonly rect: Rect; readonly level: AnnotationLevel; readonly px: number; readonly lines: number; readonly text: (Rect & { readonly shown: string }) | null };

const INDEX_CELL = 512;
const MINIMUM_SIZE = 40;
const MAXIMUM_SIZE = 20000;
const FRAME_PADDING = 24;
const FRAME_HEADING = 40;
const INSET = 4;
const FAR_PX = 11;
export const ANNOTATION_DEFAULT_SIZE: Readonly<Record<AnnotationKind, { readonly width: number; readonly height: number }>> = { canvasComment: { width: 240, height: 80 }, canvasFrame: { width: 320, height: 200 } };

/** 📥️ The annotations a scene carries; anything malformed is left out. */
export function parseAnnotations(capabilitiesJson: string | null | undefined): readonly Annotation[] {
  try {
    const rows = (JSON.parse(capabilitiesJson ?? "{}") as { annotations?: unknown }).annotations;
    return Array.isArray(rows) ? (rows as Annotation[]).filter((row) => (row.kind === "canvasComment" || row.kind === "canvasFrame") && typeof row.id === "string" && typeof row.text === "string" && [row.x, row.y, row.width, row.height].every(Number.isFinite)) : [];
  } catch {
    return [];
  }
}

/** 🧽️ The capabilities without annotations, for a view that shows another level of the document. */
export function withoutAnnotations(capabilitiesJson: string | null | undefined): string | undefined {
  if (!capabilitiesJson?.includes('"annotations"')) return capabilitiesJson ?? undefined;
  const { annotations: _, ...rest } = JSON.parse(capabilitiesJson) as Record<string, unknown>;
  return JSON.stringify(rest);
}

/** 📦️ The world boxes of graph nodes, whose position is their centre. */
export function nodeBoxes(nodes: readonly { readonly id: string; readonly x: number; readonly y: number; readonly width: number; readonly height: number }[]): readonly Box[] {
  return nodes.map((node) => ({ id: node.id, left: node.x - node.width / 2, top: node.y - node.height / 2, width: node.width, height: node.height }));
}

export function annotationBox(annotation: Annotation): Box {
  return { id: annotation.id, left: annotation.x, top: annotation.y, width: annotation.width, height: annotation.height };
}

export function overlaps(a: Rect, b: Rect): boolean {
  return a.left < b.left + b.width && b.left < a.left + a.width && a.top < b.top + b.height && b.top < a.top + a.height;
}

/** 🗺️ A grid over boxes, so a lookup costs what is near the asked rectangle rather than what the document holds. */
export function boxIndex(boxes: readonly Box[]): (rect: Rect) => readonly Box[] {
  const cells = new Map<string, number[]>();
  const span = (rect: Rect) => [Math.floor(rect.left / INDEX_CELL), Math.floor((rect.left + rect.width) / INDEX_CELL), Math.floor(rect.top / INDEX_CELL), Math.floor((rect.top + rect.height) / INDEX_CELL)] as const;
  boxes.forEach((box, at) => {
    const [x0, x1, y0, y1] = span(box);
    for (let x = x0; x <= x1; x += 1) for (let y = y0; y <= y1; y += 1) (cells.get(`${x},${y}`) ?? cells.set(`${x},${y}`, []).get(`${x},${y}`)!).push(at);
  });
  return (rect) => {
    const [x0, x1, y0, y1] = span(rect);
    if ((x1 - x0 + 1) * (y1 - y0 + 1) > boxes.length) return boxes.filter((box) => overlaps(box, rect));
    const found = new Set<number>();
    for (let x = x0; x <= x1; x += 1) for (let y = y0; y <= y1; y += 1) for (const at of cells.get(`${x},${y}`) ?? []) if (overlaps(boxes[at]!, rect)) found.add(at);
    return [...found].sort((a, b) => a - b).map((at) => boxes[at]!);
  };
}

/** 🧲️ What a drag of `target` carries: for a frame, the nodes and comments whose centre it holds and the frames wholly inside it, by the geometry when the drag starts. */
export function annotationMembers(target: Annotation, nodes: readonly Box[], annotations: readonly Annotation[]): readonly string[] {
  if (target.kind !== "canvasFrame") return [target.id];
  const frame = annotationBox(target);
  const holds = (x: number, y: number) => x >= frame.left && x <= frame.left + frame.width && y >= frame.top && y <= frame.top + frame.height;
  const centred = (box: Box) => holds(box.left + box.width / 2, box.top + box.height / 2);
  const inside = annotations.filter((other) => other.id !== target.id && (other.kind === "canvasComment" ? centred(annotationBox(other)) : holds(other.x, other.y) && holds(other.x + other.width, other.y + other.height) && other.width * other.height < target.width * target.height));
  return [target.id, ...nodes.filter(centred).map((box) => box.id), ...inside.map((other) => other.id)];
}

export function screenRect(rect: Rect, camera: Camera, size: Size): Rect {
  return { left: (rect.left - camera.x) * camera.zoom + size.w / 2, top: (rect.top - camera.y) * camera.zoom + size.h / 2, width: rect.width * camera.zoom, height: rect.height * camera.zoom };
}

/** 🔭️ The world rectangle the view shows. */
export function viewRect(camera: Camera, size: Size): Rect {
  return { left: camera.x - size.w / 2 / camera.zoom, top: camera.y - size.h / 2 / camera.zoom, width: size.w / camera.zoom, height: size.h / camera.zoom };
}

export function annotationLevel(zoom: number): AnnotationLevel {
  return zoom < 0.4 ? "far" : zoom < 0.8 ? "middle" : "near";
}

export function annotationTextPx(zoom: number): number {
  return annotationLevel(zoom) === "far" ? FAR_PX : Math.min(20, Math.max(11, 14 * zoom));
}

/** 🔍️ How one annotation is drawn: its screen rectangle and where its text goes without covering a node, or no text where none would be legible. */
export function annotationLook(annotation: Annotation, camera: Camera, size: Size, near: (rect: Rect) => readonly Box[]): AnnotationLook {
  const rect = screenRect(annotationBox(annotation), camera, size);
  const level = annotationLevel(camera.zoom);
  const px = annotationTextPx(camera.zoom);
  const line = Math.round(px * 1.35);
  const nodesOn = (screen: Rect): readonly Rect[] =>
    near({ left: (screen.left - size.w / 2) / camera.zoom + camera.x, top: (screen.top - size.h / 2) / camera.zoom + camera.y, width: screen.width / camera.zoom, height: screen.height / camera.zoom }).map((box) => screenRect(box, camera, size));
  const none = { rect, level, px, lines: 0, text: null };
  const width = rect.width - 2 * INSET;
  if (width < 3 * px) return none;
  if (annotation.kind === "canvasFrame") {
    const shown = annotation.text.split("\n")[0]!;
    if (shown === "") return none;
    const places = [...(rect.height >= line + 2 * INSET ? [rect.top + INSET] : []), rect.top - line - INSET];
    const top = places.find((at) => nodesOn({ left: rect.left + INSET, top: at, width, height: line }).length === 0);
    return top === undefined ? none : { rect, level, px, lines: 1, text: { left: rect.left + INSET, top, width, height: line, shown } };
  }
  if (level === "far") return none;
  const area = { left: rect.left + INSET, top: rect.top + INSET, width, height: rect.height - 2 * INSET };
  const bottom = Math.min(area.top + area.height, ...nodesOn(area).map((box) => box.top));
  const lines = Math.floor((bottom - area.top) / line);
  if (lines < 1 || annotation.text === "") return none;
  const shownLines = level === "middle" ? 1 : lines;
  return { rect, level, px, lines: shownLines, text: { ...area, height: shownLines * line, shown: level === "middle" ? annotation.text.split("\n")[0]! : annotation.text } };
}

export type AnnotationOperation = Readonly<Record<string, unknown>> & { readonly operation: string };

export function clampAnnotationSize(value: number): number {
  return Math.min(MAXIMUM_SIZE, Math.max(MINIMUM_SIZE, Math.round(value)));
}

/** 📋️ The clipboard fragment holding one annotation, as a paste or another document reads it. */
export function annotationFragment(annotation: Annotation): string {
  const params = [
    { key: "width", value: String(annotation.width) },
    { key: "height", value: String(annotation.height) },
    { key: "color", value: annotation.color },
  ];
  return JSON.stringify({ schema: "s.flow.clipboard", nodes: [{ id: annotation.id, kind: annotation.kind, label: annotation.text, params, position: { x: annotation.x, y: annotation.y } }], edges: [] });
}

/** 🆕️ A new annotation: a frame goes around the chosen boxes when there are any, else it and a comment take their default size at `at`. */
export function newAnnotation(kind: AnnotationKind, at: { readonly x: number; readonly y: number }, chosen: readonly Box[], text: string, token: string): Annotation {
  const base = { id: `${kind === "canvasFrame" ? "frame" : "comment"}-${token}`, kind, text, color: kind === "canvasFrame" ? "blue" : "yellow" } as const;
  if (kind !== "canvasFrame" || chosen.length === 0) return { ...base, x: Math.round(at.x), y: Math.round(at.y), ...ANNOTATION_DEFAULT_SIZE[kind] };
  const left = Math.min(...chosen.map((box) => box.left)) - FRAME_PADDING;
  const top = Math.min(...chosen.map((box) => box.top)) - FRAME_HEADING;
  const right = Math.max(...chosen.map((box) => box.left + box.width)) + FRAME_PADDING;
  const bottom = Math.max(...chosen.map((box) => box.top + box.height)) + FRAME_PADDING;
  return { ...base, x: Math.round(left), y: Math.round(top), width: clampAnnotationSize(right - left), height: clampAnnotationSize(bottom - top) };
}

export function createOperation(annotation: Annotation): AnnotationOperation {
  return { operation: "paste", text: annotationFragment(annotation), x: annotation.x, y: annotation.y };
}

export function moveOperation(ids: readonly string[], dx: number, dy: number, gestureId: string): AnnotationOperation {
  return { operation: "move", gestureId, nodeIds: ids, dx, dy };
}

/** 🖼️ A frame's move names the frame alone: the guest takes along what it encloses, so one row holds any number of members. */
export function frameMoveOperation(id: string, dx: number, dy: number, gestureId: string): AnnotationOperation {
  return { operation: "moveFrame", gestureId, nodeId: id, dx, dy };
}

/** 🚚️ The row that moves `target` by hand: a frame takes its members, a comment goes alone. */
export function annotationMoveOperation(target: Annotation, dx: number, dy: number, gestureId: string): AnnotationOperation {
  return target.kind === "canvasFrame" ? frameMoveOperation(target.id, dx, dy, gestureId) : moveOperation([target.id], dx, dy, gestureId);
}

/** 🧲️ What copy, cut and duplicate on an annotation take: all its members, or only the annotation and the members selected beside it when some are, or when Alt is held. */
export function annotationScope(target: string, members: readonly string[], selected: readonly string[], alt: boolean): readonly string[] {
  const picked = members.filter((id) => id !== target && selected.includes(id));
  return alt || picked.length > 0 ? [target, ...picked] : members;
}

export function paramOperation(id: string, key: "text" | "width" | "height" | "color", value: string | number): AnnotationOperation {
  return { operation: "setNodeParam", nodeId: id, key, value };
}

export function deleteOperation(id: string): AnnotationOperation {
  return { operation: "delete", nodeIds: [id], synapseIds: [] };
}

export function duplicateOperation(ids: readonly string[]): AnnotationOperation {
  return { operation: "duplicate", nodeIds: ids };
}

export type AnnotationKey = { readonly key: string; readonly code?: string; readonly shiftKey?: boolean; readonly ctrlKey?: boolean; readonly metaKey?: boolean; readonly altKey?: boolean };
export type AnnotationIntent = { readonly type: "edit" } | { readonly type: "copy" | "cut"; readonly ids: readonly string[] } | { readonly type: "rows"; readonly operations: readonly AnnotationOperation[] };

const ARROWS: Readonly<Record<string, readonly [number, number]>> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
export const ANNOTATION_KEY_STEP = 10;

/** ⌨️ What a key on a focused annotation asks for; `null` leaves the key to the graph. */
export function annotationKeyIntent(event: AnnotationKey, target: Annotation, members: readonly string[], gestureId: string, selected: readonly string[] = []): AnnotationIntent | null {
  const command = Boolean(event.ctrlKey || event.metaKey);
  const key = (event.altKey && event.code?.startsWith("Key") ? event.code.slice(3) : event.key).toLowerCase();
  if (command && (key === "c" || key === "x" || key === "d")) {
    const ids = annotationScope(target.id, members, selected, Boolean(event.altKey));
    return key === "d" ? { type: "rows", operations: [duplicateOperation(ids)] } : { type: key === "c" ? "copy" : "cut", ids };
  }
  if (command || event.altKey) return null;
  if (event.key === "Enter" || event.key === "F2") return { type: "edit" };
  if (event.key === "Delete" || event.key === "Backspace") return { type: "rows", operations: [deleteOperation(target.id)] };
  const arrow = ARROWS[event.key];
  if (!arrow) return null;
  const [dx, dy] = [arrow[0] * ANNOTATION_KEY_STEP, arrow[1] * ANNOTATION_KEY_STEP];
  if (!event.shiftKey) return { type: "rows", operations: [annotationMoveOperation(target, dx, dy, gestureId)] };
  return { type: "rows", operations: [dx !== 0 ? paramOperation(target.id, "width", clampAnnotationSize(target.width + dx)) : paramOperation(target.id, "height", clampAnnotationSize(target.height + dy))] };
}

/** ➕️ The kind a key on the canvas itself creates: `c` a comment, `Shift+C` a frame. */
export function annotationCreateKey(event: AnnotationKey): AnnotationKind | null {
  return event.ctrlKey || event.metaKey || event.altKey || event.key.toLowerCase() !== "c" ? null : event.shiftKey ? "canvasFrame" : "canvasComment";
}
