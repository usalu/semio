/** 🚫️ Documents whose stored archive a program did not take. None is written into that folder again until a load takes it completely, and the person is told until then. @see ./🧪️tests/🟦️.tsx */
export type UnloadedDocumentV1 = Readonly<{
  documentId: string;
  folders: readonly string[];
  name: string;
  cancelled: boolean;
  dismissed?: boolean;
  keeping?: boolean;
  keepFailed?: boolean;
  kept?: Readonly<{ name: string; download: () => void }>;
  keep?: () => void;
  copy?: () => void;
  reload?: () => void;
}>;

/** 📒️ The shell's one record of unloaded documents. A row is keyed by its document and folders, so the same document loaded from another folder unblocks nothing; a hub document holds no folder. A row whose stored file was kept aside blocks nothing and stays, with its download, until it is hidden. */
export class UnloadedDocumentsV1 {
  #rows: readonly UnloadedDocumentV1[] = [];
  readonly #listeners = new Set<() => void>();

  readonly rows = (): readonly UnloadedDocumentV1[] => this.#rows;

  readonly subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  };

  mark(row: UnloadedDocumentV1): void {
    this.#publish([...this.#others(row.documentId, row.folders), row]);
  }

  loaded(documentId: string, folders: readonly string[]): void {
    const others = this.#rows.filter((row) => row.kept !== undefined || this.#others(documentId, folders).includes(row));
    if (others.length !== this.#rows.length) this.#publish(others);
  }

  holds(folder: string, documentId: string): boolean {
    return this.#rows.some((row) => row.kept === undefined && row.documentId === documentId && row.folders.includes(folder));
  }

  find(key: Pick<UnloadedDocumentV1, "documentId" | "folders">): UnloadedDocumentV1 | undefined {
    return this.#rows.find((row) => row.documentId === key.documentId && row.folders.join("\n") === key.folders.join("\n"));
  }

  patch(key: Pick<UnloadedDocumentV1, "documentId" | "folders">, change: Partial<Omit<UnloadedDocumentV1, "documentId" | "folders">>): void {
    const found = this.find(key);
    if (found !== undefined) this.#publish(this.#rows.map((row) => (row === found ? { ...row, ...change } : row)));
  }

  dismiss(dismissed: UnloadedDocumentV1): void {
    this.#publish(this.#rows.map((row) => (row === dismissed ? { ...row, dismissed: true } : row)));
  }

  #others(documentId: string, folders: readonly string[]): readonly UnloadedDocumentV1[] {
    return this.#rows.filter((row) => row.documentId !== documentId || (row.folders.length > 0 && !row.folders.some((folder) => folders.includes(folder))));
  }

  #publish(rows: readonly UnloadedDocumentV1[]): void {
    this.#rows = rows;
    for (const listener of this.#listeners) listener();
  }
}

/** 🪧️ The record every writer of a kept document and the notice share. */
export const unloadedDocumentsV1 = new UnloadedDocumentsV1();

/** 📁️ The folders a set of persistence bindings writes into. */
export function folderPathsV1(bindings: readonly Readonly<{ kind: string; path?: string }>[]): readonly string[] {
  return bindings.flatMap((binding) => (binding.kind === "folder" && binding.path !== undefined ? [binding.path] : []));
}
