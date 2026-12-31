import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import corpus from "./🔣️.json";
import sessionSchema from "../../🧬️schema/🔣️.json";
import { requireBrowserGeometrySessionV1, SemioGeometrySession } from "../../🟦️.ts";

/** 🧬️ Current first-party method contract refuses incomplete generated implementations without adopting a fallback. */
test("neutral geometry binding admission requires every current method before use", () => {
  const validate = new Ajv({ strict: true }).compile({
    type: "object",
    additionalProperties: false,
    required: ["methods"],
    properties: { methods: { type: "array", minItems: 11, maxItems: 11, uniqueItems: true, items: { type: "string" } } },
  });
  const database = new Database(":memory:");
  try {
    expect(validate(corpus)).toBe(true);
    database.exec("create table methods(name text primary key)");
    const insert = database.query("insert into methods values(?)");
    const current = Object.fromEntries(corpus.methods.map((name) => [name, () => {}]));
    expect(requireBrowserGeometrySessionV1(current) as unknown).toBe(current);
    for (const name of corpus.methods) {
      insert.run(name);
      const incomplete = { ...current };
      delete incomplete[name];
      expect(() => requireBrowserGeometrySessionV1(incomplete)).toThrow(/regenerate/);
    }
    expect(database.query("select count(*) count from methods").get()).toEqual({ count: 11 });
    const source = ts.createSourceFile("binding.ts", readFileSync(new URL("../../🟦️.ts", import.meta.url), "utf8"), ts.ScriptTarget.Latest, true);
    const contract = source.statements.find((node): node is ts.InterfaceDeclaration => ts.isInterfaceDeclaration(node) && node.name.text === "BrowserGeometrySession");
    if (!contract) throw Error("Actual geometry interface required");
    expect(contract.members.map((member) => member.name?.getText(source)).sort()).toEqual([...corpus.methods].sort());
  } finally {
    database.close();
  }
});

test("exact GLB admission calls the owned binary binding only for schema-bounded inputs", async () => {
  const { SemioExactGlbByteLengthV1: byteLength, SemioExactSolidHandleV1: handle } = sessionSchema.$defs;
  const validator = new Ajv({ strict: true });
  const acceptsLength = validator.compile(byteLength);
  const acceptsHandle = validator.compile(handle);
  const calls: Uint8Array[] = [];
  const base = Object.fromEntries(corpus.methods.map(name => [name, () => {}]));
  const binding = { ...base, import_exact_glb(bytes: Uint8Array) { calls.push(bytes); return "owned-exact-solid"; } };
  const current = new SemioGeometrySession(async () => requireBrowserGeometrySessionV1(binding));
  for (const size of [0, byteLength.minimum - 1, byteLength.minimum, byteLength.maximum, byteLength.maximum + 1]) {
    const bytes = new Uint8Array(size);
    if (acceptsLength(size)) {
      expect(acceptsHandle(await current.importExactGlb(bytes))).toBe(true);
      expect(calls.at(-1)).toBe(bytes);
    } else await expect(current.importExactGlb(bytes)).rejects.toThrow("geometry.exact-glb-size");
  }
  expect(calls).toHaveLength(2);
  const unrelated = new SemioGeometrySession(async () => requireBrowserGeometrySessionV1(base));
  await expect(unrelated.importExactGlb(new Uint8Array(byteLength.minimum))).rejects.toThrow("geometry.exact-glb-binding-required");
  const malformed = new SemioGeometrySession(async () => requireBrowserGeometrySessionV1({ ...base, import_exact_glb: () => ({}) }));
  await expect(malformed.importExactGlb(new Uint8Array(byteLength.minimum))).rejects.toThrow("geometry.exact-glb-handle");
});

test("exact difference reports its stages and closes cancelled ownership before returning", async () => {
  const schema = new Ajv({ strict: true }).addKeyword("x-semio-formats").addSchema(sessionSchema);
  const validates = schema.getSchema(`${sessionSchema.$id}#/$defs/SemioExactSolidJobReceiptV1`)!;
  const base = Object.fromEntries(corpus.methods.map(name => [name, () => {}]));
  const events: string[] = [];
  let turns = 0;
  let cancelling = false;
  const binding = {
    ...base,
    begin_exact_difference(stock: string, cutter: string) { events.push(`${stock}/${cutter}`); turns = 0; cancelling = false; },
    cancel_exact_solid() { events.push("cancel"); turns = 0; cancelling = true; },
    step_exact_solid() {
      const receipt = (++turns === 1) ? { phase: cancelling ? "retiring" : "working" }
        : cancelling ? { phase: "cancelled" } : { phase: "ready", handle: "result" };
      expect(validates(receipt)).toBe(true);
      events.push(receipt.phase);
      return JSON.stringify(receipt);
    },
  };
  const session = new SemioGeometrySession(async () => requireBrowserGeometrySessionV1(binding));
  expect(await session.exactDifference("stock", "cutter", { onProgress: receipt => events.push(`progress:${receipt.phase}`) })).toBe("result");
  expect(events).toEqual(["stock/cutter", "working", "progress:working", "ready"]);
  events.length = 0;
  const cancel = new AbortController();
  await expect(session.exactDifference("stock", "cutter", {
    signal: cancel.signal,
    onProgress: () => cancel.abort(),
  })).rejects.toThrow("geometry.exact-solid-cancelled");
  expect(events).toEqual(["stock/cutter", "working", "cancel", "retiring", "cancelled"]);
});

test("closing a browser session retires its pending exact difference first", async () => {
  const events: string[] = [];
  const base = Object.fromEntries(corpus.methods.map(name => [name, () => {}]));
  const owner = new SemioGeometrySession(async () => requireBrowserGeometrySessionV1({
    ...base,
    begin_exact_difference() { events.push("begin-cut"); },
    step_exact_solid() { return JSON.stringify({ phase: events.includes("cancel-cut") ? "cancelled" : "working" }); },
    cancel_exact_solid() { events.push("cancel-cut"); },
    begin_close() { events.push("begin-close"); },
    next_close_copy_byte_demand() { return 0; },
    next_close_capacity_byte_demand() { return 0; },
    next_close_release_byte_demand() { return 0; },
    next_close_depth_demand() { return 0; },
    close_step() { return '{"phase":"complete","items":0,"copyBytes":0,"capacityBytes":0,"releaseBytes":0}'; },
    terminal_is_empty() { return true; },
    free() { events.push("free"); },
  }));
  let closing: Promise<void> | undefined;
  const cut = owner.exactDifference("stock", "cutter", { onProgress: () => { closing = owner.close(); } });
  await expect(cut).rejects.toThrow("geometry.exact-solid-cancelled");
  expect(closing).toBeDefined();
  await closing;
  expect(events).toEqual(["begin-cut", "cancel-cut", "begin-close", "free"]);
});

test("exact placement takes one finite row-major affine snapshot", async () => {
  const schema = new Ajv({ strict: true }).compile(sessionSchema.$defs.SemioExactAffineV1);
  const base = Object.fromEntries(corpus.methods.map(name => [name, () => {}]));
  const expected = [1, 0, 0, 3, 0, 1, 0, 4, 0, 0, 1, 5];
  let received: number[] | undefined;
  const binding = {
    ...base,
    begin_exact_placement(source: string, affine: Float64Array) {
      expect(source).toBe("cutter");
      received = [...affine];
    },
    step_exact_solid() { return '{"phase":"ready","handle":"placed"}'; },
    cancel_exact_solid() {},
  };
  const owner = new SemioGeometrySession(async () => requireBrowserGeometrySessionV1(binding));
  const matrix = new Float64Array(expected);
  const placed = owner.exactPlacement("cutter", matrix);
  matrix[3] = 900;
  expect(await placed).toBe("placed");
  expect(received).toEqual(expected);
  expect(schema(received)).toBe(true);
  for (const invalid of [[1], [...expected.slice(0, -1), Infinity]]) {
    expect(schema(invalid)).toBe(false);
    await expect(owner.exactPlacement("cutter", new Float64Array(invalid))).rejects.toThrow("geometry.exact-affine");
  }
});

for (const family of ["bore", "orthogonal"] as const) test(`exact ${family} preview transfers indexed source proof and retires its read owner`, async () => {
  const cutterCount = family === "orthogonal" ? 2 : 1;
  const base = Object.fromEntries(corpus.methods.map(name => [name, () => {}]));
  const validate = new Ajv({ strict: true }).addKeyword("x-semio-formats").addSchema(sessionSchema)
    .getSchema(`${sessionSchema.$id}#/$defs/SemioExactPreviewReceiptV1`)!;
  const floats = { positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], normals: [0, 0, 1, 0, 0, 1, 0, 0, 1], edgePositions: [0, 0, 0, 1, 0, 0] };
  const ints = { indices: [0, 1, 2, 0, 2, 1], faceIds: [6, 6], edgeIds: [14], vertexIds: [0xffffffff, 0xffffffff, 0xffffffff] };
  const events: string[] = [];
  let turns = 0;
  let closing = false;
  const owner = new SemioGeometrySession(async () => requireBrowserGeometrySessionV1({
    ...base,
    begin_exact_preview() { events.push("open"); },
    step_exact_preview() {
      const receipt = closing ? { phase: "closed" } : (++turns === 1 ? { phase: "working", completed: 1, total: 2 } : { phase: "ready" });
      expect(validate(receipt)).toBe(true);
      events.push(receipt.phase);
      return JSON.stringify(receipt);
    },
    close_exact_preview() { closing = true; events.push("close"); },
    exact_preview_floats(key: keyof typeof floats, offset: number, count: number) { return new Float32Array(floats[key].slice(offset, offset + count)); },
    exact_preview_indices(key: keyof typeof ints, offset: number, count: number) { return new Uint32Array(ints[key].slice(offset, offset + count)); },
    exact_preview_face_source(face: number) { expect(face).toBe(6); return cutterCount; },
    exact_preview_edge_seam(edge: number) { expect(edge).toBe(14); return family === "bore"; },
    exact_preview_cutter_count() { return cutterCount; },
    exact_preview_family() { return family; },
    ...(family === "orthogonal" ? {
      exact_preview_edge_source(edge: number) { expect(edge).toBe(14); return cutterCount; },
      exact_preview_edge_feature(edge: number) { expect(edge).toBe(14); return false; },
    } : {}),
    exact_preview_source_label() { return "9007199254740993"; },
    exact_preview_component_label(domain: string, id: number) {
      events.push(`${domain}:${id}`);
      return domain === "face" ? "101" : "102";
    },
  }));
  const result = await owner.previewExact("owned-stock", 0.01);
  expect([...result.indices]).toEqual(ints.indices);
  expect([...result.triangleSources]).toEqual([cutterCount, cutterCount]);
  expect([...result.edgeSeams]).toEqual([family === "bore" ? 1 : 0]);
  expect(result.edgeSources && [...result.edgeSources]).toEqual(family === "orthogonal" ? [cutterCount] : undefined);
  expect(result.edgeFeatures && [...result.edgeFeatures]).toEqual(family === "orthogonal" ? [0] : undefined);
  expect(result.certificate).toEqual({ family, solidLabel: "9007199254740993", cutterCount });
  expect(result.labels).toEqual({ faces: [{ id: 6, label: "101" }], edges: [{ id: 14, label: "102" }] });
  expect(events).toEqual(["open", "working", "ready", "face:6", "edge:14", "close", "closed"]);
});


test("exact preview yields for cancellation while reading persistent topology labels", async () => {
  const base = Object.fromEntries(corpus.methods.map(name => [name, () => {}]));
  const signal = new AbortController();
  const floats = { positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], normals: [0, 0, 1, 0, 0, 1, 0, 0, 1], edgePositions: [0, 0, 0, 1, 0, 0] };
  const ints = { indices: [0, 1, 2], faceIds: [6], edgeIds: [14], vertexIds: [0, 1, 2] };
  let closed = false;
  const labels: string[] = [];
  const owner = new SemioGeometrySession(async () => requireBrowserGeometrySessionV1({
    ...base,
    begin_exact_preview() {},
    step_exact_preview() { return JSON.stringify({ phase: closed ? "closed" : "ready" }); },
    close_exact_preview() { closed = true; },
    exact_preview_floats(key: keyof typeof floats, offset: number, count: number) { return new Float32Array(floats[key].slice(offset, offset + count)); },
    exact_preview_indices(key: keyof typeof ints, offset: number, count: number) { return new Uint32Array(ints[key].slice(offset, offset + count)); },
    exact_preview_cutter_count() { return 1; },
    exact_preview_family() { return "bore"; },
    exact_preview_source_label() { return "1"; },
    exact_preview_face_source() { return 1; },
    exact_preview_edge_seam() { return false; },
    exact_preview_component_label(domain: string) {
      labels.push(domain);
      if (domain === "face") {
        setTimeout(() => signal.abort(), 0);
        const deadline = performance.now() + 12;
        while (performance.now() < deadline) {}
      }
      return domain === "face" ? "2" : "3";
    },
  }));
  await expect(owner.previewExact("owned-stock", 0.01, { signal: signal.signal })).rejects.toThrow("geometry.exact-solid-cancelled");
  expect(labels).toEqual(["face"]);
  expect(closed).toBe(true);
});

test("session readiness awaits its owned initialization", async () => {
  let resolve!: (value: ReturnType<typeof requireBrowserGeometrySessionV1>) => void;
  const initialization = new Promise<ReturnType<typeof requireBrowserGeometrySessionV1>>(done => { resolve = done; });
  const session = new SemioGeometrySession(() => initialization); let ready = false;
  const waiting = session.ready().then(() => { ready = true; });
  await Promise.resolve(); expect(ready).toBe(false);
  resolve(requireBrowserGeometrySessionV1(Object.fromEntries(corpus.methods.map(name => [name, () => {}]))));
  await waiting; expect(ready).toBe(true);
});
