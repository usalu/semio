/** 🫙️ The folder the laws of kept documents share: it answers like the static site's browser data and writes an existing entry only for a caller who read its latest state. */
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { isKeptDocumentIdV1 } from "../../🏷️name/🟦️.ts";

export type Folder = Record<string, string>;
export const archiveOf = (content: string): Uint8Array => encodeDocumentArchiveBytes({ parent_pack: new TextEncoder().encode(content), parent_spr: new Uint8Array(), members: [] });
export const contentOf = (bytes: Uint8Array): string => new TextDecoder().decode(new Uint8Array(decodeDocumentArchiveBytes(bytes).parent_pack));

/** 🫙️ One folder of entries, with the fault a law injects. */
export class FakeFolder {
  readonly entries = new Map<string, { bytes: Uint8Array; version: number }>();
  readonly #seen = new Map<string, number>();
  fault: string | null = null;
  writes: string[] = [];

  constructor(folder: Folder) {
    for (const [id, content] of Object.entries(folder)) this.entries.set(id, { bytes: archiveOf(content), version: 1 });
  }

  readonly request = (async (input: string, init?: RequestInit): Promise<Response> => {
    const id = new URL(input, "http://folder").searchParams.get("documentId")!;
    const held = this.entries.get(id);
    if (init?.method !== "PUT") {
      if (this.fault === "refuse-read") return new Response("no", { status: 500 });
      if (held === undefined) return new Response(null, { status: 204 });
      this.#seen.set(id, held.version);
      const bytes = this.fault === "damage-copy" && isKeptDocumentIdV1(id) ? held.bytes.slice(0, -1) : held.bytes;
      return new Response(bytes.slice(), { status: 200 });
    }
    if ((this.fault === "refuse-copy" && isKeptDocumentIdV1(id)) || (this.fault === "refuse-replace" && !isKeptDocumentIdV1(id))) return new Response("no", { status: 500 });
    if (held !== undefined && this.#seen.get(id) !== held.version) return new Response("document.changed", { status: 409 });
    const version = (held?.version ?? 0) + 1;
    this.entries.set(id, { bytes: new Uint8Array(init.body as ArrayBuffer), version });
    this.#seen.set(id, version);
    this.writes.push(id);
    return new Response(new Uint8Array(), { status: 200 });
  }) as unknown as typeof fetch;

  other(id: string, content: string): void {
    this.entries.set(id, { bytes: archiveOf(content), version: (this.entries.get(id)?.version ?? 0) + 1 });
  }

  contents(): Folder {
    return Object.fromEntries([...this.entries].map(([id, entry]) => [id, contentOf(entry.bytes)]));
  }
}
