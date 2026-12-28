/** 🔑️ Converts an exact static-site storage address into the browser backbone read URL. */
export function staticAutosaveDocumentV1(origin, key) {
  const pieces = key.split("\n");
  if (pieces.length !== 2) return undefined;
  const [uri, documentId] = pieces;
  if (!documentId || !uri.startsWith("folder://") || !uri.replaceAll("\\", "/").includes("/os/autosave/")) return undefined;
  const url = new URL("/semio-backbone", origin);
  url.searchParams.set("uri", uri);
  url.searchParams.set("documentId", documentId);
  return [documentId, url.href];
}

/** 🗄️ Reads the addresses from the production browser store without creating or changing the database. */
export async function staticDocumentKeysV1(databaseName) {
  if (!(await indexedDB.databases()).some(database => database.name === databaseName)) return [];
  return await new Promise((resolve, reject) => {
    const opening = indexedDB.open(databaseName);
    opening.onupgradeneeded = () => opening.transaction.abort();
    opening.onerror = () => reject(opening.error);
    opening.onsuccess = () => {
      const database = opening.result;
      const reading = database.transaction("documents", "readonly").objectStore("documents").getAllKeys();
      reading.onerror = () => { database.close(); reject(reading.error); };
      reading.onsuccess = () => { database.close(); resolve(reading.result.filter(key => typeof key === "string")); };
    };
  });
}
