/** 🗂️ The documents this device keeps: the commands that reach them, their order and times, and their names. */
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import type { OpenDocumentSession } from "../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";
import type { LocalDocument } from "@semio-tech/framework/config/mutations";
import type { StoragePort } from "@semio-tech/framework";
import { localCatalogBindingV1 } from "../🗂️local-catalog/🟦️.ts";
import declared from "./🧫️fixtures/🔣️.json";

export const LOCAL_DOCUMENT_COMMANDS_V1 = declared.commands;

/** 🔐️ Hands a field's typed value over before a document shortcut acts: leaving the field commits it, and focus returns. */
export function commitFocusedFieldV1(focused: Element | null): void {
  const field = focused as (HTMLElement & { isContentEditable?: boolean }) | null;
  if (field === null || !(field.matches("input, textarea, select") || field.isContentEditable)) return;
  field.blur();
  field.focus();
}

/** 🗣️ One text of the document list in `locale`, `{name}` and `{time}` filled. */
export function localDocumentTextV1(key: keyof typeof declared.texts, locale: string, value = ""): string {
  return localizedLabelTextV1(declared.texts[key], locale).replace(/\{(name|time)\}/gu, () => value);
}

/** 🕰️ Documents with a surface to open them, last changed first, each with that time in the reader's language; the kept time until the change time is known. */
export function localDocumentRowsV1(documents: readonly LocalDocument[], locale: string, changed: ReadonlyMap<string, number> = new Map()): readonly Readonly<{ document: LocalDocument; time: string; since: "changed" | "added" }>[] {
  const format = new Intl.DateTimeFormat(locale === "" ? undefined : locale, { dateStyle: "medium", timeStyle: "short" });
  return documents
    .filter((document) => document.surface !== undefined)
    .map((document) => ({ document, at: changed.get(document.documentId) ?? document.admittedAtMs }))
    .sort((left, right) => right.at - left.at || left.document.documentId.localeCompare(right.document.documentId))
    .map(({ document, at }) => ({ document, time: format.format(at), since: changed.has(document.documentId) ? ("changed" as const) : ("added" as const) }));
}

/** 🔢️ `base`, or `base 2`, `base 3`, … whichever no kept document is called yet. */
export function freeDocumentNameV1(base: string, documents: readonly Readonly<{ name: string }>[]): string {
  const taken = new Set(documents.map((document) => document.name));
  let name = base;
  for (let index = 2; taken.has(name); index += 1) name = `${base} ${index}`;
  return name;
}

/** 🏷️ The documents as they are shown: one stored without a name is called `untitled`, in the current language, numbered among the others. */
export function namedLocalDocumentsV1<Document extends Readonly<{ name: string }>>(documents: readonly Document[], untitled: string): readonly Document[] {
  const named: Document[] = documents.filter((entry) => entry.name !== "");
  return documents.map((entry) => {
    if (entry.name !== "") return entry;
    const shown = { ...entry, name: freeDocumentNameV1(untitled, named) };
    named.push(shown);
    return shown;
  });
}

/** 🏷️ A document stored without a name is called `untitled`, never the empty text; `null` stays "no document". */
export function unnamedAsUntitledV1(name: string | null, untitled: string): string | null {
  return name === "" ? untitled : name;
}

/** 📛️ The open document's name: its kept one, else the one keeping it would give, `null` where nothing can keep it (`untitled` is `null`). */
export function currentDocumentNameV1(documents: readonly Readonly<{ documentId: string; name: string }>[], documentId: string | null, untitled: string | null): string | null {
  if (documentId === null) return null;
  const named = untitled === null ? documents : namedLocalDocumentsV1(documents, untitled);
  return named.find((entry) => entry.documentId === documentId)?.name ?? (untitled === null ? null : freeDocumentNameV1(untitled, named));
}

/** ✏️ The name as the catalogue accepts it: trimmed, 1 to 256 bytes, no control characters; `null` otherwise. */
export function documentNameV1(raw: string): string | null {
  const name = raw.trim();
  return name !== "" && new TextEncoder().encode(name).length <= 256 && !/[\u0000-\u001f\u007f]/u.test(name) ? name : null;
}

/** 🔖️ On the root element while the page title names a document: whoever else titles the page then leaves it alone. */
export const DOCUMENT_TITLED_ATTRIBUTE_V1 = "data-semio-document-titled";

/** 🏷️ The page title: the document first, so several browser tabs can be told apart. */
export function documentTitleV1(name: string | null, base: string): string {
  return name === null || name === "" ? base : `${name} — ${base}`;
}

/** 🔖️ The document a program had open and the window that was current, for the next load of the page. */
export type LastDocumentV1 = Readonly<{ documentId: string; path: string; windowId: string | null }>;

/** 🛑️ Cancels startup recall when a person takes control. */
export function watchStartupRecallV1(input: EventTarget, controller: AbortController): () => void {
  const cancel = () => controller.abort();
  for (const event of ["pointerdown", "keydown", "drop"]) input.addEventListener(event, cancel, true);
  return () => { controller.abort(); for (const event of ["pointerdown", "keydown", "drop"]) input.removeEventListener(event, cancel, true); };
}

/** 🔖️ The exact kept document eligible for startup recall. */
export function startupRecallCandidateV1(last: LastDocumentV1 | null, documents: readonly LocalDocument[], pluginId: string, appId: string, guard: Readonly<{locked:boolean;edited:boolean;open:boolean}>): LocalDocument | null {
  if (!last || guard.locked || guard.edited || guard.open) return null;
  const found = documents.filter(document => document.documentId === last.documentId && document.surface?.pluginId === pluginId && document.surface.appId === appId && localCatalogBindingV1(document).path === last.path);
  return found.length === 1 ? found[0]! : null;
}

/** 🗝️ Where {@link LastDocumentV1} of one program is stored. */
export function lastDocumentKeyV1(pluginId: string, appId: string): string {
  return `semio.lastDocument.${pluginId}/${appId}`;
}

/** 🪜️ The stores of one shell, nearest first: the tab's own only where the shell owns the page, since the tab storage is not namespaced per shell. */
export function lastDocumentStoresV1(shell: Readonly<{ ownsPage: boolean; storage: StoragePort }>): readonly StoragePort[] {
  return shell.ownsPage ? [createTabStoragePortV1(), shell.storage] : [shell.storage];
}

/** 📑️ The storage of this browser tab alone; a blocked or absent storage degrades to an empty one. */
export function createTabStoragePortV1(): StoragePort {
  return {
    get: (key) => {
      try {
        return globalThis.sessionStorage?.getItem(key) ?? null;
      } catch {
        return null;
      }
    },
    set: (key, value) => {
      try {
        globalThis.sessionStorage?.setItem(key, value);
      } catch {}
    },
    remove: (key) => {
      try {
        globalThis.sessionStorage?.removeItem(key);
      } catch {}
    },
  };
}

/** ✍️ Records it in every store: the tab's own first, then the device's, which a new tab starts from. */
export function rememberLastDocumentV1(stores: readonly StoragePort[], key: string, last: LastDocumentV1): void {
  for (const store of stores) store.set(key, JSON.stringify(last));
}

/** 📖️ The first readable record of the stores, in their order. */
export function recallLastDocumentV1(stores: readonly StoragePort[], key: string): LastDocumentV1 | null {
  for (const store of stores) {
    try {
      const { documentId, path, windowId } = JSON.parse(store.get(key) ?? "null") as Partial<LastDocumentV1>;
      if (typeof documentId === "string" && documentId !== "" && typeof path === "string" && path !== "") return { documentId, path, windowId: typeof windowId === "string" ? windowId : null };
    } catch {}
  }
  return null;
}

/** 🪢️ The attachments a swap has released and not yet replaced: while one is noted, it is the document's binding. A restart
 * that {@link ReleasedDocumentsV1.claim claims} it takes it over, so the swap no longer reopens it. */
export class ReleasedDocumentsV1<Session> {
  private readonly released = new Map<string, Session>();

  note(key: string, session: Session): void {
    this.released.set(key, session);
  }

  holds(key: string, session: Session): boolean {
    return this.released.get(key) === session;
  }

  settle(key: string, session: Session): void {
    if (this.holds(key, session)) this.released.delete(key);
  }

  claim(belongs: (session: Session) => boolean): [string, Session][] {
    const taken = [...this.released].filter(([, session]) => belongs(session));
    for (const [key] of taken) this.released.delete(key);
    return taken;
  }
}

export const releasedDocumentsV1 = new ReleasedDocumentsV1<OpenDocumentSession>();

/** 🗃️ The documents a program instance has, for a restart to hand over: the released binding of a swap still under way
 * stands for its document, over anything the swap has opened so far. */
export function documentsOfInstanceV1<Session>(open: ReadonlyMap<string, Session>, released: ReleasedDocumentsV1<Session>, belongs: (session: Session) => boolean): [string, Session][] {
  const taken = new Map(released.claim(belongs));
  return [...taken, ...[...open].filter(([key, session]) => !taken.has(key) && belongs(session))];
}

/** 🔓️ Lets a document the shell autosaves by itself be kept under its identity. `release` notes its binding with the
 * complete `archive` and then closes its session, `commit` drops the note once the new binding is written and recorded,
 * `restore` reopens the old one when keeping failed. */
export function autosaveReleaseV1<Session>(port: Readonly<{ open: () => Session | undefined; key: (session: Session) => string; hold: (session: Session, archive: Uint8Array) => void; released: ReleasedDocumentsV1<Session>; close: (session: Session) => Promise<void>; reopen: (session: Session) => Promise<unknown> }>): Readonly<{ release: (archive: Uint8Array) => Promise<void>; commit: () => void; restore: () => Promise<void> }> {
  let released: Session | undefined;
  const settle = (): Session | undefined => {
    const session = released;
    released = undefined;
    if (session === undefined || !port.released.holds(port.key(session), session)) return undefined;
    port.released.settle(port.key(session), session);
    return session;
  };
  return {
    release: async (archive) => {
      const session = port.open();
      if (session === undefined) return;
      released = session;
      port.hold(session, archive);
      port.released.note(port.key(session), session);
      await port.close(session);
    },
    commit: () => void settle(),
    restore: async () => {
      const session = settle();
      if (session !== undefined) await port.reopen(session);
    },
  };
}
