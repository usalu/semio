/** 🗂️ Staged args, pick lists: the rows a reference input asks the open document for, what a search keeps of them and what the live selection preselects. */
import { createContext } from "../../../../⚛️react-port/🟦️.ts";

/** 🏷️ One pickable document entity. */
export type ArgumentOption = { readonly id: string; readonly name: string };

/** 🔎️ The document query capability that answers the rows of the entity kinds a reference input names. */
export const ARGUMENT_OPTIONS_CAPABILITY = "semio.argument-options";

/** 📮️ Asks the open document for the rows of `kinds`; `undefined` when it does not answer the query. */
export type ArgumentOptionsSource = (kinds: readonly string[], signal: AbortSignal) => Promise<readonly ArgumentOption[] | undefined>;

/** 🚚️ One query of the open document, over whichever way the document is reached. */
export type ArgumentOptionsTransport = (capability: string, payload: Uint8Array, signal: AbortSignal) => Promise<Uint8Array | undefined>;

/** 📏️ The most bytes of one answer: a server-hosted document answers no more than this per query. */
export const ARGUMENT_OPTIONS_PAGE_BYTES = 2048;
/** 🧱️ The most rows a list collects over its pages. */
export const ARGUMENT_OPTIONS_MAXIMUM_ROWS = 5000;

export const ArgumentOptionsContext = createContext<{ readonly options: ArgumentOptionsSource; readonly selection: (domain: string | undefined) => readonly string[] } | null>(null);

/** 📤️ The payload of the page that starts at row `from`. */
export function argumentOptionsRequest(kinds: readonly string[], language: string, from: number): Uint8Array {
  return new TextEncoder().encode(JSON.stringify({ kinds, language, from, limit: ARGUMENT_OPTIONS_PAGE_BYTES }));
}

/** 📬️ One page of an answer, `next` naming the row the following page starts at; `undefined` for anything else. */
export function argumentOptionsAnswer(answer: Uint8Array | undefined): { readonly rows: readonly ArgumentOption[]; readonly next: number | null } | undefined {
  if (answer === undefined) return undefined;
  try {
    const page = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(answer));
    const rows: unknown = page?.rows;
    const next: unknown = page?.next;
    return Array.isArray(rows) && rows.every((row) => typeof row?.id === "string" && typeof row?.name === "string") && (next === null || Number.isSafeInteger(next)) ? { rows, next: next as number | null } : undefined;
  } catch {
    return undefined;
  }
}

/** 📚️ The source that collects the pages of one list over `transport`; a page that does not advance ends the list. */
export function argumentOptionsSource(transport: ArgumentOptionsTransport, language: string): ArgumentOptionsSource {
  return async (kinds, signal) => {
    const rows: ArgumentOption[] = [];
    let from = 0;
    while (!signal.aborted && rows.length < ARGUMENT_OPTIONS_MAXIMUM_ROWS) {
      const page = argumentOptionsAnswer(await transport(ARGUMENT_OPTIONS_CAPABILITY, argumentOptionsRequest(kinds, language, from), signal));
      if (page === undefined) return undefined;
      rows.push(...page.rows);
      if (page.next === null || page.next <= from) break;
      from = page.next;
    }
    return rows;
  };
}

/** 🔍️ The rows whose name holds every word of `query`, ignoring case, plus every row already picked. */
export function searchedOptions(rows: readonly ArgumentOption[], query: string, picked: readonly string[]): readonly ArgumentOption[] {
  const words = query.toLocaleLowerCase().split(/\s+/).filter(Boolean);
  return words.length === 0 ? rows : rows.filter((row) => picked.includes(row.id) || words.every((word) => row.name.toLocaleLowerCase().includes(word)));
}

/** 🎯️ The ids the live selection preselects: the selected ids that are rows, capped at one for a single pick. */
export function preselectedOptions(rows: readonly ArgumentOption[], selection: readonly string[], many: boolean): readonly string[] {
  const listed = selection.filter((id) => rows.some((row) => row.id === id));
  return many ? listed : listed.slice(0, 1);
}
