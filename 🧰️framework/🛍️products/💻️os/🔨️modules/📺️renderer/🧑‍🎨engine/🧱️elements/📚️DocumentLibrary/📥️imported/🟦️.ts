/** 📥️ An imported file becomes a browser document of its own: stored under a new library id before anything shows it, so that no unstored document is ever on screen. */
import { freeDocumentNameV1 } from "../../🏛️ShellHost/🗂️local-documents/🟦️.ts";

export type ImportedDocumentPortsV1 = Readonly<{
  list(): Promise<readonly Readonly<{ name: string }>[]>;
  create(name: string): Promise<string>;
  archive(): Promise<Uint8Array>;
  references(key: string, archive: Uint8Array): Promise<readonly string[]>;
  write(key: string, archive: Uint8Array, references: readonly string[]): Promise<Readonly<{ ok: true }> | Readonly<{ ok: false; reason: string }>>;
  publish(): Promise<boolean>;
  discard(key: string): Promise<void>;
}>;

/** 🏷️ The file's name without its ending; dots inside the name stay. */
export function importedDocumentNameV1(file: string): string {
  return file.replace(/\.[^.]*$/u, "") || file;
}

/** 🚪️ The one way a program of this page comes to be kept and shown (New, an opened file, a save): where the page has the browser library it is kept there and nowhere else, since only the
 * library is read at the next start; a program the library already holds is only shown. */
export async function keepShownProgramV1<T>(ports: Readonly<{ library: boolean; held(): boolean; keepInLibrary(publish: () => Promise<boolean>): Promise<unknown>; keepInFolder(): Promise<T>; publish(): Promise<boolean>; unattached(error: unknown, retry: () => void): void }>): Promise<T | boolean> {
  if (!ports.library) return ports.keepInFolder();
  if (ports.held()) return ports.publish();
  let published = false;
  const keep = (publish: () => Promise<boolean>): Promise<unknown> => ports.keepInLibrary(publish);
  const tell = (error: unknown): void => ports.unattached(error, () => void keep(async () => true).catch(tell));
  try {
    await keep(async () => (published = await ports.publish()));
  } catch (error) {
    if (!published) throw error;
    tell(error);
  }
  return published;
}

/** 🫧️ A new entry whose byte files are held before anything is written under it, so that no cleanup elsewhere takes them while it comes to be. */
export async function storeHeldDocumentV1(ports: Readonly<{ create(): Promise<string>; hold(key: string): Promise<readonly string[]>; write(key: string, references: readonly string[]): Promise<Readonly<{ ok: true }> | Readonly<{ ok: false; reason: string }>>; discard(key: string): Promise<void> }>): Promise<string> {
  const key = await ports.create();
  try {
    const written = await ports.write(key, await ports.hold(key));
    if (!written.ok) throw new Error(`browser-document.not-stored: ${written.reason}`);
    return key;
  } catch (error) {
    await ports.discard(key);
    throw error;
  }
}

/** 🗄️ Stores, then publishes. Whatever fails leaves no entry behind, and the document shown before stays the shown one. */
export async function storeImportedDocumentV1(ports: ImportedDocumentPortsV1, name: string): Promise<string> {
  const key = await ports.create(name === "" ? "" : freeDocumentNameV1(name, await ports.list()));
  try {
    const archive = await ports.archive();
    const written = await ports.write(key, archive, await ports.references(key, archive));
    if (!written.ok) throw new Error(`browser-document.not-stored: ${written.reason}`);
    if (!(await ports.publish())) throw new Error("import.publication-unavailable");
    return key;
  } catch (error) {
    await ports.discard(key);
    throw error;
  }
}
