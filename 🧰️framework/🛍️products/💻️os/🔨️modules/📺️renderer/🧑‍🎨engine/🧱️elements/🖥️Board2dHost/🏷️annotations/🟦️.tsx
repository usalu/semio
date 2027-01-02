type Annotation = { id: string; text: string; x: number; y: number };

function annotations(frame: string): Annotation[] {
  try {
    const value: unknown = JSON.parse(frame);
    if (!value || typeof value !== "object") return [];
    const source = value as { edges?: unknown; handles?: unknown };
    return [source.edges, source.handles].flatMap((rows) => Array.isArray(rows) ? rows : []).slice(0, 128).filter((row): row is Annotation =>
      row && typeof row.id === "string" && typeof row.text === "string" && typeof row.x === "number" && Number.isFinite(row.x) && typeof row.y === "number" && Number.isFinite(row.y));
  } catch { return []; }
}

/** 🏷️ Renders the board's bounded screen-space edge and port labels. */
export function BoardAnnotations({ frame }: { readonly frame: string }) {
  const rows = annotations(frame);
  return rows.length ? <div aria-hidden="true" className="pointer-events-none absolute inset-0 overflow-hidden">{rows.map((row, index) =>
    <span key={index} className="absolute whitespace-nowrap text-xs" style={{ left: row.x, top: row.y, transform: "translate(-50%, -50%)" }}>{row.text}</span>)}</div> : null;
}
