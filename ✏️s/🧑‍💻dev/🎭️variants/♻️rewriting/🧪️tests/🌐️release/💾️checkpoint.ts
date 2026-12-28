/** 💾️ Read the current browser document's committed archive revision. */
export async function durableBrowserDocumentRevision(): Promise<number> {
  const name = "semio-local-documents";
  const id = localStorage.getItem(`${name}:last`);
  if (id === null) return 0;
  const database = await new Promise<IDBDatabase>((resolve, reject) => {
    const opening = indexedDB.open(name);
    opening.onupgradeneeded = () => opening.transaction?.abort();
    opening.onsuccess = () => resolve(opening.result);
    opening.onerror = () => reject(opening.error);
  });
  try {
    return await new Promise<number>((resolve, reject) => {
      const reading = database.transaction("heads");
      const head = reading.objectStore("heads").get([id]);
      reading.oncomplete = () => resolve(head.result?.revision ?? 0);
      reading.onabort = () => reject(reading.error);
    });
  } finally {
    database.close();
  }
}
