export const roomJournalKey = "semio-acoustic-room-journal";
export const roomDatabaseName = "semio-acoustic-room";
export const roomObjectStore = "ledger";

export function createRoomStore(indexedDB) {
  if (!indexedDB) return undefined;
  let connection;

  function open() {
    if (connection) return connection;
    const opening = new Promise((resolve, reject) => {
      const request = indexedDB.open(roomDatabaseName, 1);
      request.onupgradeneeded = () => request.result.createObjectStore(roomObjectStore);
      request.onerror = () => reject(request.error);
      request.onblocked = () => reject(new Error("Room database is blocked."));
      request.onsuccess = () => {
        const database = request.result;
        if (connection !== opening) {
          database.close();
          return;
        }
        database.onclose = () => clear(opening);
        database.onversionchange = () => {
          clear(opening);
          database.close();
        };
        resolve(database);
      };
    });
    connection = opening;
    opening.catch(() => clear(opening));
    return opening;
  }

  function clear(opening) {
    if (connection === opening) connection = undefined;
  }

  async function beginTransaction(mode) {
    const opening = open();
    const database = await opening;
    try {
      return database.transaction(roomObjectStore, mode);
    } catch (error) {
      if (error?.name !== "InvalidStateError") throw error;
      clear(opening);
      return (await open()).transaction(roomObjectStore, mode);
    }
  }

  async function transaction(mode, update) {
    const transaction = await beginTransaction(mode);
    return new Promise((resolve, reject) => {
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
