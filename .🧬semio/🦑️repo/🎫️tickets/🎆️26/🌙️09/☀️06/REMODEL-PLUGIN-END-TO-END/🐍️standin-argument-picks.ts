/** 🗂️ Stand-in for `ShellHelpers/…/📝️staged-args/🗂️picks`: the named rows a reference argument picks from. */
import { createContext } from "../../../../⚛️react-port/🟦️.ts";

export type ArgumentOption = Readonly<{ id: string; name: string }>;
export type ArgumentOptionsSource = (kinds: readonly string[], signal: AbortSignal) => Promise<readonly ArgumentOption[] | undefined>;

export const ArgumentOptionsContext = createContext<Readonly<{ options: ArgumentOptionsSource; selection: (domain: string | undefined) => readonly string[] }> | null>(null);

/** 🔌️ Asks the program for the rows of `kinds`; `undefined` when it has no such list. */
export function argumentOptionsSource(query: (capability: string, payload: Uint8Array, signal: AbortSignal) => Promise<Uint8Array | undefined>, language: string): ArgumentOptionsSource {
  return async (kinds, signal) => {
    const answer = await query("argument.options", new TextEncoder().encode(JSON.stringify({ kinds, language })), signal);
    if (answer === undefined) return undefined;
    const rows = (JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(answer)) as { rows?: unknown }).rows;
    return Array.isArray(rows) ? rows.filter((row): row is ArgumentOption => typeof row?.id === "string" && typeof row?.name === "string") : undefined;
  };
}

/** ✅️ The selected ids the list holds, one only for a single reference. */
export function preselectedOptions(rows: readonly ArgumentOption[], selected: readonly string[], many: boolean): readonly string[] {
  const held = selected.filter((id) => rows.some((row) => row.id === id));
  return many ? held : held.slice(0, 1);
}

/** 🔍️ The rows whose name or id contains the query, plus the kept ones. */
export function searchedOptions(rows: readonly ArgumentOption[], query: string, kept: readonly string[]): readonly ArgumentOption[] {
  const needle = query.trim().toLocaleLowerCase();
  return rows.filter((row) => needle === "" || kept.includes(row.id) || row.name.toLocaleLowerCase().includes(needle) || row.id.toLocaleLowerCase().includes(needle));
}
