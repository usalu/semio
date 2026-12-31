/** 🗄️ An in-memory `IDBFactory` with the parts of IndexedDB the blob store uses: versioned upgrade, key-path stores, multi-entry
 * and compound indexes, generated keys, atomic transactions that run one at a time and commit once they have no pending request, and an
 * injectable byte quota checked at commit. It is a test double, not an IndexedDB implementation.
 * @see https://w3c.github.io/IndexedDB/#transaction-lifecycle */
type Value = Record<string, unknown>;
type Key = string | number | (string | number)[];
type Table = { keyPath: string; autoIncrement: boolean; next: number; rows: Map<string | number, Value>; indexes: Map<string, { keyPath: string | string[]; multiEntry: boolean }> };
type Database = { version: number; tables: Map<string, Table>; queue: (() => void)[]; busy: boolean };
/** 💽️ Where a double survives its process: read once at construction, written at each readwrite commit before `oncomplete`. */
export type IndexedDbDisk = Readonly<{ read(): Map<string, Pick<Database, "version" | "tables">> | undefined; write(databases: Map<string, Pick<Database, "version" | "tables">>): void }>;
export type TransactionTrace = Readonly<{ stores: readonly string[]; mode: string; durability: string; outcome: "complete" | "abort" }>;

const compare = (left: Key, right: Key): number => {
  if (Array.isArray(left) && Array.isArray(right)) {
    for (let at = 0; at < Math.min(left.length, right.length); at++) {
      const order = compare(left[at]!, right[at]!);
      if (order) return order;
    }
    return left.length - right.length;
  }
  if (Array.isArray(left)) return 1;
  if (Array.isArray(right)) return -1;
  if (typeof left !== typeof right) return typeof left === "number" ? -1 : 1;
  return left < right ? -1 : left > right ? 1 : 0;
};
const footprint = (tables: Map<string, Table>): number =>
  [...tables.values()].reduce((sum, table) => sum + [...table.rows.values()].reduce((bytes, row) => bytes + ((row.bytes as ArrayBuffer | undefined)?.byteLength ?? JSON.stringify(row, (_, value) => (typeof value === "bigint" ? String(value) : value)).length), 0), 0);

export class IndexedDbDouble {
  quota = Number.POSITIVE_INFINITY;
  readonly trace: TransactionTrace[] = [];
  private readonly databases = new Map<string, Database>();

  private readonly disk?: IndexedDbDisk;

  constructor(disk?: IndexedDbDisk) {
    this.disk = disk;
    for (const [name, stored] of disk?.read() ?? []) this.databases.set(name, { ...stored, queue: [], busy: false });
  }

  rows(database: string, store: string): Value[] {
    return [...(this.databases.get(database)?.tables.get(store)?.rows.values() ?? [])].map(row => structuredClone(row));
  }

  corrupt(database: string, store: string, key: string): void {
    const row = this.databases.get(database)!.tables.get(store)!.rows.get(key)!;
    new Uint8Array(row.bytes as ArrayBuffer)[0]! ^= 0xff;
  }

  get factory(): IDBFactory {
    return { open: (name: string, version: number) => this.open(name, version) } as unknown as IDBFactory;
  }

  private open(name: string, version: number) {
    const opening: Value = {};
    setImmediate(() => {
      let database = this.databases.get(name);
      const fresh = !database;
      if (!database) this.databases.set(name, (database = { version, tables: new Map(), queue: [], busy: false }));
      opening.result = this.connection(database);
      if (fresh) (opening.onupgradeneeded as () => void)?.();
      (opening.onsuccess as () => void)?.();
    });
    return opening;
  }

  private connection(database: Database) {
    return {
      close: () => undefined,
      createObjectStore: (name: string, { keyPath, autoIncrement = false }: { keyPath: string; autoIncrement?: boolean }) => {
        const table: Table = { keyPath, autoIncrement, next: 1, rows: new Map(), indexes: new Map() };
        database.tables.set(name, table);
        return { createIndex: (index: string, path: string | string[], options?: { multiEntry?: boolean }) => table.indexes.set(index, { keyPath: path, multiEntry: options?.multiEntry === true }) };
      },
      transaction: (stores: string | string[], mode: string, options?: { durability?: string }) => this.transaction(database, [stores].flat(), mode, options?.durability ?? "default"),
    };
  }

  private transaction(database: Database, stores: string[], mode: string, durability: string) {
    const jobs: (() => void)[] = [];
    let work: Map<string, Table> | undefined, finished = false;
    const transaction: Value = { error: null };

    const finish = (outcome: "complete" | "abort", error: unknown = null) => {
      if (finished) return;
      finished = true;
      if (outcome === "complete") for (const [name, table] of work!) database.tables.set(name, table);
      transaction.error = error;
      if (outcome === "complete" && mode === "readwrite") this.disk?.write(new Map([...this.databases].map(([name, { version, tables }]) => [name, { version, tables }])));
      this.trace.push({ stores, mode, durability, outcome });
      database.busy = false;
      setImmediate(() => {
        ((outcome === "complete" ? transaction.oncomplete : transaction.onabort) as () => void)?.();
        database.queue.shift()?.();
      });
    };

    const step = () => {
      if (finished) return;
      const job = jobs.shift();
      if (job) {
        job();
        setImmediate(step);
      } else if (footprint(new Map([...database.tables, ...work!])) > this.quota && footprint(work!) > footprint(new Map(stores.map(name => [name, database.tables.get(name)!])))) {
        finish("abort", new DOMException("quota", "QuotaExceededError"));
      } else finish("complete");
    };

    const start = () => {
      if (finished) return database.queue.shift()?.();
      database.busy = true;
      work = new Map(stores.map(name => [name, { ...database.tables.get(name)!, rows: new Map(database.tables.get(name)!.rows) }]));
      setImmediate(step);
    };
    if (database.busy || database.queue.length) database.queue.push(start);
    else {
      database.busy = true;
      setImmediate(start);
    }

    const request = <T>(run: () => T) => {
      if (finished) throw new DOMException("inactive", "TransactionInactiveError");
      const pending: Value = {};
      jobs.push(() => {
        pending.result = run();
        (pending.onsuccess as () => void)?.();
      });
      return pending;
    };

    const cursor = (entries: () => { key: Key; primaryKey: string | number }[], direction = "next") => {
      const pending: Value = {};
      let found: { key: Key; primaryKey: string | number }[] | undefined, at = 0;
      const advance = (target?: Key) => {
        jobs.push(() => {
          found ??= entries();
          if (target !== undefined) {
            const order = direction === "prev" ? -1 : 1;
            while (at < found.length && compare(found[at]!.key, target) * order < 0) at++;
          }
          const entry = found[at++];
          pending.result = entry ? { ...entry, continue: advance } : null;
          (pending.onsuccess as () => void)?.();
        });
      };
      advance();
      return pending;
    };

    transaction.abort = () => {
      if (finished) throw new DOMException("finished", "InvalidStateError");
      finish("abort");
    };
    transaction.objectStore = (name: string) => {
      const table = () => work!.get(name)!;
      const writable = () => {
        if (mode !== "readwrite") throw new DOMException("readonly", "ReadOnlyError");
      };
      return {
        get: (key: string | number) => request(() => structuredClone(table().rows.get(key))),
        openKeyCursor: (_range: null, direction = "next") => cursor(() => [...table().rows.keys()]
          .sort((left, right) => compare(left, right) * (direction === "prev" ? -1 : 1))
          .map(key => ({ key, primaryKey: key })), direction),
        put: (value: Value) => {
          writable();
          const copy = structuredClone(value);
          return request(() => table().rows.set(copy[table().keyPath] as string, copy));
        },
        add: (value: Value) => {
          writable();
          const copy = structuredClone(value);
          return request(() => {
            if (table().autoIncrement) copy[table().keyPath] ??= table().next++;
            const key = copy[table().keyPath] as number;
            if (table().rows.has(key)) throw new DOMException("exists", "ConstraintError");
            table().rows.set(key, copy);
            return key;
          });
        },
        delete: (key: string | number) => {
          writable();
          return request(() => void table().rows.delete(key));
        },
        index: (index: string) => {
          const entries = (): { key: Key; primaryKey: string | number }[] => {
            const { keyPath, multiEntry } = table().indexes.get(index)!;
            return [...table().rows.entries()]
              .flatMap(([primaryKey, row]) => {
                const key = Array.isArray(keyPath) ? keyPath.map(path => row[path] as number) : (row[keyPath] as Key);
                const valid = (part: unknown): part is string | number => typeof part === "string" || typeof part === "number";
                if (Array.isArray(key)) {
                  if (multiEntry) return key.filter(valid).map(part => ({ key: part, primaryKey }));
                  return key.every(valid) ? [{ key, primaryKey }] : [];
                }
                return valid(key) ? [{ key, primaryKey }] : [];
              })
              .sort((left, right) => compare(left.key, right.key) || compare(left.primaryKey, right.primaryKey));
          };
          const matching = (key: Key) => entries().filter(entry => compare(entry.key, key) === 0);
          return {
            get: (key: Key) => request(() => structuredClone(table().rows.get(matching(key)[0]?.primaryKey as string))),
            getKey: (key: Key) => request(() => matching(key)[0]?.primaryKey),
            getAll: (key: Key) => request(() => matching(key).map(entry => structuredClone(table().rows.get(entry.primaryKey)))),
            getAllKeys: (key: Key) => request(() => matching(key).map(entry => entry.primaryKey)),
            openKeyCursor: (_range?: null, direction?: string) => cursor(() => entries().filter((entry, at, all) => direction !== "nextunique" || at === 0 || compare(all[at - 1]!.key, entry.key) !== 0)),
          };
        },
      };
    };
    return transaction;
  }
}
