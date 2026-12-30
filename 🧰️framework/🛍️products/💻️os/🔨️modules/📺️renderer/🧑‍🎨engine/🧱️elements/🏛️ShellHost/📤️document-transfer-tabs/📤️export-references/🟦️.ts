/** 📤️ Which byte files an exported document carries. Export is the way out when anything else goes wrong, so it never fails for want of the history's list: where that cannot be read the files of the
 * shown state go along, where even those cannot the document alone, and the person is told which it was. */
export async function exportByteReferencesV1<Reference>(ports: Readonly<{ whole(): Promise<readonly Reference[]>; current(): Promise<readonly Reference[]>; tell(sentence: Readonly<{ en: string; de: string }>): void; signal: AbortSignal; present?(reference: Reference): Promise<boolean>; name?(reference: Reference): string }>): Promise<readonly Reference[]> {
  const attempt = async (read: () => Promise<readonly Reference[]>): Promise<readonly Reference[] | null> => {
    try {
      return await read();
    } catch (error) {
      ports.signal.throwIfAborted();
      console.warn("[os-shell] the byte files of an export could not be listed", error);
      return null;
    }
  };
  const held = async (references: readonly Reference[]): Promise<readonly Reference[]> => {
    if (ports.present === undefined) return references;
    const found: Reference[] = [], gone: string[] = [];
    for (const reference of references) {
      if (await ports.present(reference)) found.push(reference);
      else gone.push(ports.name?.(reference) ?? String(reference));
    }
    if (gone.length > 0) ports.tell({ en: `Exported without files that are not on this device: ${gone.join(", ")}`, de: `Ohne Dateien exportiert, die nicht auf diesem Gerät sind: ${gone.join(", ")}` });
    return found;
  };
  const whole = await attempt(ports.whole);
  if (whole !== null) return held(whole);
  const current = await attempt(ports.current);
  ports.tell(current === null
    ? { en: "The document was exported without its attached files: their list could not be read.", de: "Das Dokument wurde ohne angehängte Dateien exportiert: Ihre Liste konnte nicht gelesen werden." }
    : { en: "Exported with the files of the current state only: the history's files could not be read.", de: "Nur mit den Dateien des aktuellen Stands exportiert: Die Dateien des Verlaufs konnten nicht gelesen werden." });
  return held(current ?? []);
}
