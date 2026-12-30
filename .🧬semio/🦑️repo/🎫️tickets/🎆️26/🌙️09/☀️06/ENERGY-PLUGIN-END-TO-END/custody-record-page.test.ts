/** 🗂️ Verifies ordered, exclusive and bounded record paging using a second IndexedDB implementation. */
import {expect, test} from "bun:test";
import {recoveryIndexedDbV1} from "./recovery-idb-fixture.ts";
import {indexedTransactionDoneV1, readIndexedRecordPageV1, settledIndexedRequestV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/📥️records/🟦️.ts";
import fixture from "./custody-record-page.fixture.json";

const {IDBFactory, IDBKeyRange} = await recoveryIndexedDbV1();

test("the actual IndexedDB port matches a cursor oracle for custody journal pages", async () => {
  const factory = new IDBFactory();
  Object.defineProperty(globalThis, "IDBKeyRange", {value: IDBKeyRange, configurable: true});
  const open = factory.open("custody-page", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("meta");
  const database = await settledIndexedRequestV1(open);
  try {
    const seed = database.transaction("meta", "readwrite");
    const committed = indexedTransactionDoneV1(seed);
    for (const {key, value} of fixture.records) seed.objectStore("meta").put(value, key);
    await committed;
    for (const {prefix, after, limit, values} of fixture.pages) {
      const read = database.transaction("meta", "readonly");
      const done = indexedTransactionDoneV1(read);
      const oracle = new Promise<unknown[]>((resolve, reject) => {
        const observed: unknown[] = [];
        const cursor = read.objectStore("meta").openCursor();
        cursor.onerror = () => reject(cursor.error);
        cursor.onsuccess = () => {
          const entry = cursor.result;
          if (!entry || observed.length === limit) return resolve(observed);
          const key = entry.key as IDBValidKey[];
          if (prefix.every((part, index) => part === key[index]) && (!after || factory.cmp(key, after) > 0)) observed.push(entry.value);
          entry.continue();
        };
      });
      const page = readIndexedRecordPageV1(read, "meta", prefix, after ?? undefined, limit);
      const [rows, independentlyObserved] = await Promise.all([page, oracle, done]);
      expect(independentlyObserved).toEqual(values);
      expect(rows.map(row => row.value)).toEqual(values);
      expect(rows.every(row => fixture.records.some(record => record.value === row.value && factory.cmp(record.key, [...row.key]) === 0))).toBe(true);
    }
    for (const {prefix, after, limit, refusal} of fixture.invalid) {
      const read = database.transaction("meta", "readonly");
      const done = indexedTransactionDoneV1(read);
      await expect(readIndexedRecordPageV1(read, "meta", prefix, after ?? undefined, limit)).rejects.toThrow(refusal);
      await done;
    }
  } finally {database.close();}
});
