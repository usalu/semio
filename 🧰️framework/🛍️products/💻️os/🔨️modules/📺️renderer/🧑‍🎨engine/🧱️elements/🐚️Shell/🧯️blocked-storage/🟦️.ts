/** 🧯️ A browser that blocks site data throws on the storage getters themselves; the page then keeps its small settings in memory for this visit instead of stopping. Answers whether storage is blocked.
 * @see https://developer.mozilla.org/docs/Web/API/Window/localStorage */
export function installStorageFallbackV1(host: object = globalThis): boolean {
  let blocked = false;
  for (const name of ["localStorage", "sessionStorage"] as const) {
    try {
      void (host as Partial<Record<typeof name, Storage>>)[name]?.length;
    } catch {
      blocked = true;
      const held = new Map<string, string>();
      const storage: Storage = {
        get length() { return held.size; },
        key: (index) => [...held.keys()][index] ?? null,
        getItem: (key) => held.get(String(key)) ?? null,
        setItem: (key, value) => void held.set(String(key), String(value)),
        removeItem: (key) => void held.delete(String(key)),
        clear: () => held.clear(),
      };
      Object.defineProperty(host, name, { configurable: true, value: storage });
    }
  }
  return blocked;
}
