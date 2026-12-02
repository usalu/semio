import assert from "node:assert/strict";

type Point = [number, number];
type Ring = Point[];
const [modulePath, capturePath, selected, mode = "original"] = Bun.argv.slice(2);
const trace = JSON.parse(await Bun.file(capturePath).text()).messages
  .filter((message: string) => message.startsWith("[BIM geometry] "))
  .map((message: string) => JSON.parse(message.slice(15)));
const count = Number(selected);
const run = trace.find(record => record.event === "run" && record.unionCount === count);
assert.ok(run);
const inputs = JSON.parse(trace.filter(record => record.event === "contours" && record.unionCount === count)
  .sort((a, b) => a.start - b.start).map(record => record.data).join("")) as Ring[][];

function cancel(contours: Ring[]): Ring[] {
  const coordinates = new Map<string, Point>();
  const points = contours.map(ring => ring.map(point => {
    const key = point.join(",");
    coordinates.set(key, point);
    return key;
  }));
  const outgoing = new Map<string, Map<string, number>>();
  for (const ring of points) {
    for (let index = 0; index < ring.length; index++) {
      const start = ring[index];
      const end = ring[(index + 1) % ring.length];
      if (start === end) continue;
      const predecessor = outgoing.get(end);
      const remaining = predecessor?.get(start);
      if (remaining !== undefined) {
        if (remaining === 1) predecessor!.delete(start);
        else predecessor!.set(start, remaining - 1);
        if (!predecessor!.size) outgoing.delete(end);
        continue;
      }
      const next = outgoing.get(start) ?? new Map<string, number>();
      next.set(end, (next.get(end) ?? 0) + 1);
      outgoing.set(start, next);
    }
  }
  const result: Ring[] = [];
  for (const start of [...outgoing.keys()].sort()) {
    while (outgoing.has(start)) {
      const resultRing: Ring = [];
      let cursor = start;
      do {
        resultRing.push(coordinates.get(cursor)!);
        const row = outgoing.get(cursor)!;
        const next = [...row.keys()].sort()[0];
        const multiplicity = row.get(next)!;
        if (multiplicity === 1) row.delete(next);
        else row.set(next, multiplicity - 1);
        if (!row.size) outgoing.delete(cursor);
        cursor = next;
      } while (cursor !== start);
      assert.ok(resultRing.length >= 3);
      result.push(resultRing);
    }
  }
  return result;
}

const prepared = mode === "cancelled" ? inputs.map(cancel) : inputs;
const edgeCount = (operands: Ring[][]) => operands.flat().reduce((sum, ring) => sum + ring.length, 0);
const wasm = await WebAssembly.compile(await Bun.file(modulePath).arrayBuffer());
const imports = Object.groupBy(WebAssembly.Module.imports(wasm), entry => entry.module);
const host = Object.fromEntries(Object.entries(imports).map(([namespace, entries]) => [namespace, Object.fromEntries(entries!.map(entry => {
  assert.equal(entry.kind, "function");
  return [entry.name, () => { throw Error(`Unexpected region import ${entry.module} ${entry.name}`); }];
}))]));
const { memory, cabi_realloc, bim_region_run } = new WebAssembly.Instance(wasm, host).exports as {
  memory: WebAssembly.Memory;
  cabi_realloc: (pointer: number, old: number, alignment: number, size: number) => number;
  bim_region_run: (result: number, operation: number, operands: number, callback: number, vtable: number, turns: number) => void;
};
const allocate = (size: number, alignment = 8) => size === 0 ? alignment : cabi_realloc(0, 0, alignment, size);
const mem = () => new DataView(memory.buffer);
const u32 = (at: number, value: number) => mem().setUint32(at, value, true);
const scalar = (at: number, value: number) => mem().setFloat64(at, value, true);
const header = (at: number, length: number, address: number) => [length, address, length].forEach((value, index) => u32(at + 4 * index, value));
const operands = allocate(12, 4);
const operandBase = allocate(prepared.length * 16, 4);
header(operands, prepared.length, operandBase);
for (const [operandIndex, contours] of prepared.entries()) {
  const operand = operandBase + operandIndex * 16;
  const ringBase = allocate(contours.length * 12, 4);
  header(operand, contours.length, ringBase);
  u32(operand + 12, 0);
  for (const [ringIndex, ring] of contours.entries()) {
    const vertices = allocate(ring.length * 16);
    header(ringBase + ringIndex * 12, ring.length, vertices);
    ring.forEach(([x, y], index) => {
      scalar(vertices + 16 * index, x);
      scalar(vertices + 16 * index + 8, y);
    });
  }
}
const result = allocate(128);
const turns = allocate(8);
mem().setBigUint64(turns, 1048576n, true);
const start = performance.now();
console.log(JSON.stringify({ mode, input: edgeCount(inputs), prepared: edgeCount(prepared), body: run.body.candidates }));
bim_region_run(result, run.args[1].pointer, operands, 1, run.args[4].pointer, turns);
const words = Array.from({ length: 10 }, (_, index) => mem().getUint32(result + index * 4, true));
console.log(JSON.stringify({ mode, elapsedMs: performance.now() - start, words }));
