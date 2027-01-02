import type { BoardOutlineRow } from "../🔬️board-parsing/🟦️.ts";

/** 📄️ Maximum number of outline rows shown at once. */
export const BOARD_OUTLINE_PAGE_SIZE = 64;

/** 🌳️ Keeps only rows whose domain permits selection. */
export function boardOutlineRows(rows: readonly BoardOutlineRow[], allowed: Readonly<{nodes:boolean;edges:boolean;handles:boolean}>): readonly BoardOutlineRow[] {
 return rows.filter(row => row.granularity === "node" ? allowed.nodes : row.granularity === "edge" ? allowed.edges : allowed.handles);
}

/** 🏷️ Identifies rows whose visible names need an identifier to disambiguate them. */
export function boardOutlineDuplicateIds(rows: readonly BoardOutlineRow[]): ReadonlySet<string> {
 const groups = new Map<string, string[]>();
 for (const row of rows) {
  const key = row.label.trim().toLowerCase().normalize("NFD").replace(/\p{M}/gu, "");
  const group = groups.get(key);
  if (group) group.push(row.id); else groups.set(key, [row.id]);
 }
 return new Set([...groups.values()].filter(group => group.length > 1).flat());
}

/** 🎯️ Applies the same replace or toggle selection semantics as the board. */
export function boardOutlineSelection(current: readonly string[], id: string, merge: "replace" | "invertive"): string[] {
 if (merge === "replace") return [id];
 const selected = new Set(current);
 if (selected.has(id)) selected.delete(id); else selected.add(id);
 return [...selected];
}

/** 🔎️ Searches the complete outline in cancellable bounded turns. */
export async function searchBoardOutlineRows(
 rows: readonly BoardOutlineRow[], query: string, start: number, locale: string, signal: AbortSignal,
 normalize: (text: string, locale: string) => string,
 batchSize = 256, pause: () => Promise<void> = () => new Promise(resolve => setTimeout(resolve, 0)),
 _duplicateIds?: ReadonlySet<string>,
): Promise<{id:string;offset:number} | null> {
 if (!rows.length || !query || signal.aborted) return null;
 const first = Number.isFinite(start) ? ((Math.floor(start) % rows.length) + rows.length) % rows.length : 0;
 const quantum = Number.isSafeInteger(batchSize) && batchSize > 0 ? batchSize : 256;
 for (let distance = 0; distance < rows.length; distance++) {
  if (signal.aborted) return null;
  if (distance > 0 && distance % quantum === 0) { await pause(); if (signal.aborted) return null; }
  const index = (first + distance) % rows.length, row = rows[index]!;
  if (normalize(row.label.trimStart(), locale).startsWith(query)) return {id:row.id,offset:Math.floor(index / BOARD_OUTLINE_PAGE_SIZE) * BOARD_OUTLINE_PAGE_SIZE};
 }
 return null;
}
