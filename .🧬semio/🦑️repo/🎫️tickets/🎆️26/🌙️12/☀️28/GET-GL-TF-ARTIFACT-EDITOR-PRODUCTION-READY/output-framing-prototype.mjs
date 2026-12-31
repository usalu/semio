// 🧪️ Executable ticket-only GLB framing and output-custody model; this is not the Rust producer.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const LIMIT = 805306368;
const align4 = n => {
  if (!Number.isSafeInteger(n) || n < 0 || n > 0xffffffff - 3) throw Error("extent");
  return Math.ceil(n / 4) * 4;
};
const sameView = (a, b) => a === null ? b === null : b !== null && a.buffer === b.buffer && a.byteOffset === b.byteOffset && a.byteLength === b.byteLength;

class Framer {
  constructor(jsonLength, bin) {
    this.jsonLength = jsonLength;
    this.bin = bin;
    this.jsonPadded = align4(jsonLength);
    this.binPadded = align4(bin?.length ?? 0);
    this.total = 20 + this.jsonPadded + (bin === null ? 0 : 8 + this.binPadded);
    if (!Number.isSafeInteger(this.total) || this.total > 0xffffffff || this.total > LIMIT) throw Error("extent");
    this.position = 0;
    this.confirmed = false;
    this.header = new Uint8Array(20);
    const head = new DataView(this.header.buffer);
    head.setUint32(0, 0x46546c67, true); head.setUint32(4, 2, true);
    head.setUint32(8, this.total, true); head.setUint32(12, this.jsonPadded, true);
    head.setUint32(16, 0x4e4f534a, true);
    this.binHeader = new Uint8Array(8);
    const bh = new DataView(this.binHeader.buffer);
    bh.setUint32(0, this.binPadded, true); bh.setUint32(4, 0x004e4942, true);
  }
  get done() { return this.confirmed && this.position === this.total; }
  step(input, eof, bin, output, budget) {
    if (!sameView(this.bin, bin)) throw Error("source-changed");
    const already = Math.min(this.jsonLength, Math.max(0, this.position - 20));
    const remaining = this.jsonLength - already;
    if (input.length > remaining || (eof && input.length !== remaining)) throw Error("json-length");
    if (budget === 0) return { used: 0, written: 0, work: 0 };
    const jsonEnd = 20 + this.jsonLength;
    if (this.position >= jsonEnd && !this.confirmed) {
      if (!eof) return { used: 0, written: 0, work: 0 };
      this.confirmed = true;
      return { used: 0, written: 0, work: 1 };
    }
    const maximum = Math.min(output.length, budget, this.total - this.position);
    let used = 0, written = 0;
    const binHeaderAt = 20 + this.jsonPadded;
    const binAt = binHeaderAt + (bin === null ? 0 : 8);
    while (written < maximum) {
      const pos = this.position + written;
      if (pos >= jsonEnd && !this.confirmed) break;
      if (pos < 20) {
        const count = Math.min(20 - pos, maximum - written);
        output.set(this.header.subarray(pos, pos + count), written); written += count; continue;
      }
      if (pos < jsonEnd) {
        const count = Math.min(jsonEnd - pos, input.length - used, maximum - written);
        if (!count) break;
        output.set(input.subarray(used, used + count), written); used += count; written += count; continue;
      }
      if (pos < binHeaderAt) {
        const count = Math.min(binHeaderAt - pos, maximum - written);
        output.fill(0x20, written, written + count); written += count; continue;
      }
      if (pos < binAt) {
        const offset = pos - binHeaderAt, count = Math.min(binAt - pos, maximum - written);
        output.set(this.binHeader.subarray(offset, offset + count), written); written += count; continue;
      }
      if (bin !== null && pos < binAt + bin.length) {
        const offset = pos - binAt, count = Math.min(bin.length - offset, maximum - written);
        output.set(bin.subarray(offset, offset + count), written); written += count; continue;
      }
      const count = Math.min(this.total - pos, maximum - written);
      output.fill(0, written, written + count); written += count;
    }
    this.position += written;
    return { used, written, work: written };
  }
}

class IdentityFramer {
  constructor(json) {
    if (json.length > LIMIT) throw Error("extent");
    this.json = json; this.position = 0; this.total = json.length; this.confirmed = false;
  }
  get done() { return this.confirmed && this.position === this.total; }
  step(input, eof, bin, output, budget) {
    if (bin !== null || input.buffer !== this.json.buffer || input.byteOffset !== this.json.byteOffset + this.position) throw Error("source-changed");
    const remaining = this.total - this.position;
    if (input.length > remaining || (eof && input.length !== remaining)) throw Error("json-length");
    if (budget === 0) return { used: 0, written: 0, work: 0 };
    if (this.position === this.total) {
      if (!eof) return { used: 0, written: 0, work: 0 };
      this.confirmed = true;
      return { used: 0, written: 0, work: 1 };
    }
    const count = Math.min(input.length, output.length, budget);
    output.set(input.subarray(0, count));
    this.position += count;
    return { used: count, written: count, work: count };
  }
}

class PrototypeProducer {
  constructor(json, bin, pageSize, jsonSlice, budget, identity = false) {
    this.json = json; this.bin = bin; this.pageSize = pageSize; this.jsonSlice = jsonSlice; this.budget = budget;
    this.framer = identity ? new IdentityFramer(json) : new Framer(json.length, bin); this.offset = 0;
    this.pending = null; this.pages = []; this.state = "open"; this.published = 0;
  }
  pump(busy = false) {
    if (this.state !== "open") return;
    if (this.pending !== null) {
      if (busy) return;
      this.pages.push(this.pending); this.pending = null; return;
    }
    if (this.framer.done) {
      this.state = "sealed"; this.published++; return;
    }
    const end = Math.min(this.json.length, this.offset + this.jsonSlice);
    const input = this.json.subarray(this.offset, end);
    const page = new Uint8Array(this.pageSize);
    const step = this.framer.step(input, end === this.json.length, this.bin, page, this.budget);
    this.offset += step.used;
    if (step.written) this.pending = page.subarray(0, step.written);
  }
  cancel() { if (this.state === "open") { this.pending = null; this.pages = []; this.state = "cancelled"; } }
  bytes() { assert.equal(this.state, "sealed"); return Buffer.concat(this.pages.map(page => Buffer.from(page.buffer, page.byteOffset, page.byteLength))); }
}

const fixturePath = process.argv[2];
const fixture = JSON.parse(await readFile(fixturePath, "utf8"));
let runs = 0;
for (const vector of fixture.cases) {
  const json = new TextEncoder().encode(vector.json);
  const bin = vector.bin === null ? null : Uint8Array.from(vector.bin);
  const binReference = bin === null ? null : [bin.buffer, bin.byteOffset, bin.byteLength];
  const expected = Buffer.from(vector.expected);
  for (const pageSize of [1, 2, 3, 7, 64]) for (const jsonSlice of [1, 3, 17]) for (const budget of [1, 2, 64]) {
    const producer = new PrototypeProducer(json, bin, pageSize, jsonSlice, budget);
    const first = new Uint8Array(8).fill(77);
    assert.deepEqual(producer.framer.step(new Uint8Array(0), false, bin, first, 0), { used: 0, written: 0, work: 0 });
    assert(first.every(x => x === 77));
    for (let turn = 0; turn < 100000 && producer.state === "open"; turn++) {
      if (producer.pending) {
        const pending = producer.pending, position = producer.framer.position;
        producer.pump(true);
        assert.equal(producer.pending, pending); assert.equal(producer.framer.position, position);
      }
      producer.pump(false);
    }
    assert.equal(producer.state, "sealed"); assert.equal(producer.published, 1);
    assert.deepEqual(producer.bytes(), expected, vector.name);
    if (binReference) assert.deepEqual([bin.buffer, bin.byteOffset, bin.byteLength], binReference);
    const actual = producer.bytes(), view = new DataView(actual.buffer, actual.byteOffset, actual.byteLength);
    assert.equal(view.getUint32(0, true), 0x46546c67); assert.equal(view.getUint32(8, true), actual.length);
    assert.deepEqual(JSON.parse(new TextDecoder().decode(actual.subarray(20, 20 + json.length))), JSON.parse(vector.json));
    runs++;
  }
  for (const pageSize of [1, 3, 64]) for (const budget of [1, 7]) {
    const producer = new PrototypeProducer(json, null, pageSize, 3, budget, true);
    for (let turn = 0; turn < 100000 && producer.state === "open"; turn++) {
      if (producer.pending) { const pending = producer.pending; producer.pump(true); assert.equal(producer.pending, pending); }
      producer.pump(false);
    }
    assert.equal(producer.state, "sealed");
    assert.deepEqual(producer.bytes(), Buffer.from(json));
    assert.equal(producer.published, 1);
    runs++;
  }
  for (const stop of [0, 1, 2, 7, 19]) {
    const producer = new PrototypeProducer(json, bin, 3, 2, 2);
    for (let i = 0; i < stop && producer.state === "open"; i++) producer.pump(false);
    producer.cancel();
    assert.equal(producer.state, "cancelled"); assert.equal(producer.published, 0);
    producer.pump(false); assert.equal(producer.published, 0); assert.equal(producer.pages.length, 0);
  }
}
{
  const framer = new Framer(4, null), out = new Uint8Array(8).fill(31);
  assert.throws(() => framer.step(new Uint8Array([1, 2, 3]), true, null, out, 8), /json-length/);
  assert(out.every(x => x === 31));
  assert.throws(() => new Framer(0xffffffff, null), /extent/);
  const original = Uint8Array.from([9]), changed = Uint8Array.from([9]);
  const bound = new Framer(2, original), untouched = new Uint8Array(8).fill(41);
  assert.throws(() => bound.step(new Uint8Array(0), false, changed, untouched, 8), /source-changed/);
  assert(untouched.every(x => x === 41));
}
console.log(`${runs} bounded GLB and identity page/budget cases matched the independent fixture; busy retry and cancellation held.`);
