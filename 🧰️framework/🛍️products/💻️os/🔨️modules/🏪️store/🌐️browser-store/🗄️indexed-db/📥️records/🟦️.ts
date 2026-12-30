import schema from "../../🧬️schema/🔣️.json" with {type: "json"};
import type {RecordKeyV1, RecordSetV1, RecordTransactionV1} from "../../🟦️.ts";
import {requireBrowserRecordPageV1} from "../../🧾️record-page/🟦️.ts";

const policy = schema.definitions.Policy.const;
type Reads = Pick<RecordTransactionV1, "get" | "list">;

/** 📥️ Receives the result or error of one IndexedDB request. */
export function settledIndexedRequestV1<T>(request: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

/** 🧾️ Resolves when the whole IndexedDB transaction completes. */
export function indexedTransactionDoneV1(transaction: IDBTransaction, aborted = () => new Error("IndexedDB transaction aborted")): Promise<void> {
  return new Promise((resolve, reject) => {
    transaction.oncomplete = () => resolve();
    transaction.onabort = () => reject(transaction.error ?? aborted());
  });
}

/** 📖️ Reads the browser-store key shape through one issued IndexedDB transaction. */
export function indexedRecordReadsV1(transaction: IDBTransaction): Reads {
  return {
    get: (set, key) => settledIndexedRequestV1(transaction.objectStore(set).get([...key])),
    async list(set, prefix) {
      const store = transaction.objectStore(set);
      const range = prefix.length ? IDBKeyRange.bound([...prefix], [...prefix, []], false, true) : undefined;
      const [keys, values] = await Promise.all([settledIndexedRequestV1(store.getAllKeys(range)), settledIndexedRequestV1(store.getAll(range))]);
      return keys.map((key, index) => ({key: key as unknown as RecordKeyV1, value: values[index]}));
    },
  };
}

/** 📑️ Reads at most the requested number of consecutive records under an exact prefix. */
export async function readIndexedRecordPageV1(transaction: IDBTransaction, set: RecordSetV1, prefix: RecordKeyV1, after: RecordKeyV1 | undefined, limit: number): ReturnType<RecordTransactionV1["list"]> {
  requireBrowserRecordPageV1(prefix, after, limit);
  const range = prefix.length ? IDBKeyRange.bound([...(after ?? prefix)], [...prefix, []], after !== undefined, true) : after && IDBKeyRange.lowerBound([...after], true);
  const store = transaction.objectStore(set);
  const [keys, values] = await Promise.all([settledIndexedRequestV1(store.getAllKeys(range, limit)), settledIndexedRequestV1(store.getAll(range, limit))]);
  return keys.map((key, index) => ({key: key as unknown as RecordKeyV1, value: values[index]}));
}

/** 🔍️ Observes only the requested stores in an existing browser library without acquiring writer authority. */
export async function inspectIndexedRecordsV1<T>(sets: readonly RecordSetV1[], body: (records: Reads) => Promise<T>, factory = globalThis.indexedDB): Promise<T | null> {
  if (typeof factory.databases === "function" && !(await factory.databases()).some(database => database.name === policy.name)) return null;
  const request = factory.open(policy.name);
  let missing = false;
  request.onupgradeneeded = () => {missing = true; request.transaction?.abort();};
  const database = await settledIndexedRequestV1(request).catch((error: unknown) => {if (missing) return null; throw error;});
  if (!database) return null;
  try {
    if (database.version !== policy.format) throw new DOMException("Unsupported browser library format", "VersionError");
    const transaction = database.transaction([...sets], "readonly");
    const done = indexedTransactionDoneV1(transaction);
    const [result] = await Promise.all([body(indexedRecordReadsV1(transaction)), done]);
    return result;
  } finally {database.close();}
}
