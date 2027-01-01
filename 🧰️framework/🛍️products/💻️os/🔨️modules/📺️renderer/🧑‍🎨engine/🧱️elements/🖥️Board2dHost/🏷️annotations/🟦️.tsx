/** 🏷️ Paints the board engine’s per-frame annotation projection without intercepting input. */
export function BoardAnnotations({ frame }: { frame: string }) {
  type Annotation = { id: string; text: string; x: number; y: number };
  const valid = (row: unknown): row is Annotation => {
    if (typeof row !== "object" || row === null || !("id" in row) || !("text" in row) || !("x" in row) || !("y" in row)) return false;
    return typeof row.id === "string" && typeof row.text === "string" && typeof row.x === "number" && Number.isFinite(row.x) && typeof row.y === "number" && Number.isFinite(row.y);
  };
  let edges: Annotation[] = [], handles: Annotation[] = [];
  try {
    const value: unknown = JSON.parse(frame);
    if (typeof value === "object" && value !== null) {
      if ("edges" in value && Array.isArray(value.edges)) edges = value.edges.filter(valid);
      if ("handles" in value && Array.isArray(value.handles)) handles = value.handles.filter(valid);
    }
  } catch {}
  if (!edges.length && !handles.length) return null;
  const label = (row: Annotation, kind: string) => <span key={kind + row.id} className="absolute max-w-96 overflow-hidden text-ellipsis whitespace-nowrap bg-background text-foreground text-xs" style={{ left: row.x, top: row.y, transform: kind === "handle" ? "translate(-50%, -130%)" : "translate(-50%, -50%)" }}>{row.text}</span>;
  return <div className="semio-board-2d-annotations absolute inset-0 pointer-events-none overflow-hidden">{edges.map((row) => label(row, "edge"))}{handles.map((row) => label(row, "handle"))}</div>;
}
