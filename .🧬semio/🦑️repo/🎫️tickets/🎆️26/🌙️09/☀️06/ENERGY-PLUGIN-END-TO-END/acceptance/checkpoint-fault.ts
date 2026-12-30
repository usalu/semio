export type CheckpointProbe = Readonly<{ database: string; document: string; truncate?: number }>;
export type CheckpointHead = Readonly<{ revision: number; accountedBytes: number; checkpointBytes: number; hash: string }>;

/** 🧰️ Reads or cuts the exact current checkpoint in a disposable browser profile. */
export async function inspectCheckpoint(input: CheckpointProbe, factory = indexedDB): Promise<CheckpointHead | null> {
  const settle = <T>(request: IDBRequest<T>): Promise<T> => new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  const request = factory.open(input.database);
  request.onupgradeneeded = () => request.transaction?.abort();
  const database = await settle(request);
  try {
    const transaction = database.transaction(["heads", "checkpoints"], input.truncate === undefined ? "readonly" : "readwrite");
    const done = new Promise<void>((resolve, reject) => {
      transaction.oncomplete = () => resolve();
      transaction.onabort = () => reject(transaction.error ?? Error("Checkpoint transaction aborted"));
    });
    const read = async (): Promise<CheckpointHead | null> => {
      const head = await settle(transaction.objectStore("heads").get([input.document])) as {revision: number; bytes: number; sha256: string} | undefined;
      if (!head) return null;
      const checkpoints = transaction.objectStore("checkpoints"), key = [input.document, head.revision];
      const checkpoint = await settle(checkpoints.get(key)) as {bytes: Uint8Array; sha256: string; savedAt: number} | undefined;
      if (!checkpoint || checkpoint.sha256 !== head.sha256) throw Error("Current checkpoint does not match the stored head");
      if (input.truncate !== undefined) {
        if (input.truncate !== head.revision || checkpoint.bytes.byteLength !== head.bytes || head.bytes < 2) throw Error("Expected a complete checkpoint at the exact requested revision");
        const bytes = checkpoint.bytes.slice(0, Math.floor(head.bytes / 2));
        await settle(checkpoints.put({...checkpoint, bytes}, key));
        return {revision: head.revision, accountedBytes: head.bytes, checkpointBytes: bytes.byteLength, hash: head.sha256};
      }
      return {revision: head.revision, accountedBytes: head.bytes, checkpointBytes: checkpoint.bytes.byteLength, hash: head.sha256};
    };
    const [result] = await Promise.all([read(), done]);
    return result;
  } finally {database.close();}
}
