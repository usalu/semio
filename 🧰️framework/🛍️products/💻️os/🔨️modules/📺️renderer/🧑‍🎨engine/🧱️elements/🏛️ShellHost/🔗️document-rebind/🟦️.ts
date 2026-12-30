/** 🔗️ Rebinding an open document to a new instance of its program: after a restart, and wherever else a program is replaced
 * under a document. What binds them is the document's identity: a program takes it only by loading the document's archive.
 * @see ./🧪️tests/🟦️.test.ts */

/** 🗂️ What outlives the instance: the document's identity and the last archive the shell holds of it. */
export type DocumentRebindSubjectV1 = Readonly<{ documentId: string; archive?: Uint8Array | undefined }>;

/** 🔌️ What the shell lends to one rebind. */
export interface DocumentRebindPortV1<D extends DocumentRebindSubjectV1> {
  /** Publishes the new instance as one that already holds its document, so no start document is loaded into it. */
  readonly adopt: (instanceId: number) => void;
  /** Whether the document's folder or hub holds an archive of it. */
  readonly stored: (document: D) => Promise<boolean>;
  /** Loads an archive into the instance before anything is attached to it. */
  readonly load: (document: D, instanceId: number, archive: Uint8Array) => Promise<boolean>;
  /** Attaches the instance to the document's own bindings; `holdsDocument` makes the folder merge instead of replace. */
  readonly open: (document: D, instanceId: number, holdsDocument: boolean) => Promise<boolean>;
  /** The identity of the document the instance holds now. */
  readonly identity: (instanceId: number) => Promise<string | null>;
  /** Takes back an attachment that did not give the instance its document. */
  readonly release: (document: D, instanceId: number) => void;
  readonly wait: (milliseconds: number) => Promise<void>;
}

/** 🏁️ `rebound`: the instance holds the document and is attached. `nothing-stored`: no archive of it exists anywhere, so
 * nothing was attached and no folder was written. `not-opened` and `other-document`: the attach failed and was taken back. */
export type DocumentRebindOutcomeV1 = "rebound" | "nothing-stored" | "not-opened" | "other-document";

export const DOCUMENT_REBIND_POLL_MS_V1 = 100;
export const DOCUMENT_REBIND_POLLS_V1 = 100;

/** 🔗️ Rebinds `document` to `instanceId`. */
export async function rebindDocumentV1<D extends DocumentRebindSubjectV1>(port: DocumentRebindPortV1<D>, document: D, instanceId: number): Promise<DocumentRebindOutcomeV1> {
  port.adopt(instanceId);
  const loaded = document.archive !== undefined && await port.load(document, instanceId, document.archive).catch(() => false);
  const held = loaded && (await port.identity(instanceId).catch(() => null)) === document.documentId;
  if (!held && !(await port.stored(document))) return "nothing-stored";
  if (!(await port.open(document, instanceId, held).catch(() => false))) {
    port.release(document, instanceId);
    return "not-opened";
  }
  let rebound = false;
  try {
    for (let poll = 0; poll < DOCUMENT_REBIND_POLLS_V1; poll += 1) {
      if ((await port.identity(instanceId)) === document.documentId) {
        rebound = true;
        return "rebound";
      }
      await port.wait(DOCUMENT_REBIND_POLL_MS_V1);
    }
    return "other-document";
  } finally {
    if (!rebound) port.release(document, instanceId);
  }
}
