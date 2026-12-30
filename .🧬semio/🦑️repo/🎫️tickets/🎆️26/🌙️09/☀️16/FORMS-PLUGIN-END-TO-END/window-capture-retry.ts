import Ajv from "ajv";
const root = process.cwd();
const source = root + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💾️kept-view/🪟️window-configs";
const { createKeptWindowConfigsV1 } = await import(source + "/🟦️.ts");
const fixture = await Bun.file(source + "/🧪️tests/failed-capture.json").json();
for (const row of fixture.cases) {
  const values = new Map<string, unknown>();
  let fail = false, attempts = 0, current = row.before;
  const shelf = { get: async (key: string) => structuredClone(values.get(key)), put: async (key: string, value: unknown) => { if (key === "document/" + row.document) { attempts++; if (fail) { fail = false; throw Error("transaction aborted"); } } values.set(key, structuredClone(value)); }, delete: async (key: string) => void values.delete(key) };
  let loaded: Record<string, string> = {};
  const program = { readWindowConfigPacks: async () => [{ window_id: "map", window_kind_id: "map", envelope_pack: Array.from(new TextEncoder().encode(current)) }], loadWindowConfigPack: async (_: number, entry: { window_id: string; envelope_pack: number[] }) => { loaded[entry.window_id] = new TextDecoder().decode(Uint8Array.from(entry.envelope_pack)); } };
  const configs = createKeptWindowConfigsV1(shelf, { get: () => null });
  const barrier = () => configs.restore(program, 2, "unrelated-barrier");
  if (current !== null) { configs.touch(program, 1, () => row.document, "changed"); await barrier(); }
  attempts = 0; current = row.after; fail = true;
  configs.touch(program, 1, () => row.document, "changed"); await barrier();
  configs.touch(program, 1, () => row.document, "changed"); await barrier();
  const fresh = createKeptWindowConfigsV1(shelf, { get: () => null });
  loaded = {}; await fresh.restore(program, 3, row.document);
  if (attempts !== 2 || !new Ajv().validate({ const: row.expected }, loaded)) throw Error(JSON.stringify({ case: row.name, attempts, loaded }));
  console.log(JSON.stringify({ case: row.name, attempts, loaded, independentSchemaPass: true }));
}
