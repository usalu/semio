export const roomJournalKey = "semio-acoustic-room-journal";
export const roomDatabaseName = "semio-acoustic-room";
export const roomObjectStore = "ledger";

export function createRoomStore(indexedDB) {
  if (!indexedDB) return undefined;
  let connection;

  function open() {
    connection ??= new Promise((resolve, reject) => {
      const request = indexedDB.open(roomDatabaseName, 1);
      request.onupgradeneeded = () => request.result.createObjectStore(roomObjectStore);
      request.onerror = () => reject(request.error);
      request.onblocked = () => reject(new Error("Room database is blocked."));
      request.onsuccess = () => {
        const database = request.result;
        database.onversionchange = () => {
          database.close();
          connection = undefined;
        };
        resolve(database);
      };
    });
    return connection;
  }

  async function transaction(mode, update) {
    const database = await open();
    return new Promise((resolve, reject) => {
      const transaction = database.transaction(roomObjectStore, mode);
      const ledger = transaction.objectStore(roomObjectStore);
      let result, failure;
      transaction.oncomplete = () => resolve(result);
      transaction.onabort = () => reject(failure ?? transaction.error ?? new Error("Room transaction aborted."));
      const current = ledger.get(roomJournalKey);
      current.onsuccess = () => {
        try {
          const outcome = update(current.result ?? null);
          result = outcome.value;
          if (outcome.serialized !== undefined) ledger.put(outcome.serialized, roomJournalKey);
        } catch (error) {
          failure = error;
          transaction.abort();
        }
      };
    });
  }

  return {
    read: () => transaction("readonly", (value) => ({ value })),
    transact: (update) => transaction("readwrite", update),
  };
}
