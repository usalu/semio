/** 🔎️ Reads Rust caller-location constants referenced by selected functions in the stripped requester core. */
import { readFileSync } from "node:fs";

const [file, ...selectors] = process.argv.slice(2);
const bytes = readFileSync(file);
const wanted = new Set(selectors.filter((selector) => !selector.startsWith("--location=")).map(Number));
const locationQueries = selectors.filter((selector) => selector.startsWith("--location=")).map((selector) => selector.slice("--location=".length));
let cursor = 8;

function leb(signed = false) {
  let value = 0;
  for (let shift = 0; shift < 35; shift += 7) {
    const byte = bytes[cursor++];
    value += (byte & 127) * 2 ** shift;
    if (byte < 128) return signed && (byte & 64) ? value - 2 ** (shift + 7) : value;
  }
  throw Error("Invalid WASM LEB");
}

const sections = new Map();
while (cursor < bytes.length) {
  const id = bytes[cursor++];
  const length = leb();
  sections.set(id, cursor);
  cursor += length;
}

const skipName = () => { const size = leb(); cursor += size; };
cursor = sections.get(2);
const imported = leb();
for (let index = 0; index < imported; index++) {
  skipName();
  skipName();
  if (bytes[cursor++] !== 0) throw Error("Expected requester imports to be functions");
  leb();
}

cursor = sections.get(11);
const segmentCount = leb();
const segments = [];
for (let index = 0; index < segmentCount; index++) {
  const kind = leb();
  if (kind === 2) leb();
  let address;
  if (kind !== 1) {
    if (bytes[cursor++] !== 0x41) throw Error("Unexpected active data offset expression");
    address = leb(true);
    if (bytes[cursor++] !== 0x0b) throw Error("Unexpected data offset expression end");
  }
  const size = leb();
  if (address !== undefined) segments.push({ address, size, offset: cursor });
  cursor += size;
}

function position(address, size) {
  const segment = segments.find((part) => address >= part.address && address + size <= part.address + part.size);
  return segment ? segment.offset + address - segment.address : undefined;
}

function location(address) {
  if (address % 4 !== 0) return;
  const offset = position(address, 16);
  if (offset === undefined) return;
  const fileAddress = bytes.readUInt32LE(offset);
  const length = bytes.readUInt32LE(offset + 4);
  const line = bytes.readUInt32LE(offset + 8);
  const column = bytes.readUInt32LE(offset + 12);
  if (length < 4 || length > 1024 || line < 1 || line > 10000 || column < 1 || column > 1000) return;
  const file = position(fileAddress, length);
  if (file === undefined) return;
  const path = bytes.toString("utf8", file, file + length);
  if (/^[^\s\x00-\x1f\uFFFD]+\.rs$/u.test(path)) return `${path}:${line}:${column}`;
}

const locationAddresses = new Set();
if (locationQueries.length) {
  for (const segment of segments) {
    const end = segment.address + segment.size - 16;
    for (let address = Math.ceil(segment.address / 4) * 4; address <= end; address += 4) {
      const hint = location(address);
      if (hint && locationQueries.some((query) => hint.includes(query))) locationAddresses.add(address);
    }
  }
}

function referencesLocation(start, end) {
  if (!locationAddresses.size) return false;
  for (let offset = start; offset < end; offset++) {
    if (bytes[offset] !== 0x41) continue;
    cursor = offset + 1;
    try {
      if (locationAddresses.has(leb(true)) && cursor <= end) return true;
    } catch {}
  }
  return false;
}

cursor = sections.get(10);
const defined = leb();
for (let index = imported; index < imported + defined; index++) {
  const size = leb();
  const start = cursor;
  const end = start + size;
  if (wanted.has(index) || referencesLocation(start, end)) {
    cursor = start;
    const locals = leb();
    for (let group = 0; group < locals; group++) {
      leb();
      cursor++;
    }
    const entry = cursor;
    let entryStackBytes;
    if (bytes[cursor++] === 0x23) {
      leb();
      if (bytes[cursor++] === 0x41) {
        const span = leb(true);
        if (bytes[cursor] === 0x6b) entryStackBytes = span;
      }
    }
    const entryCopyBytes = [];
    for (let offset = entry; offset < Math.min(end, entry + 128); offset++) {
      if (bytes[offset] !== 0x41) continue;
      cursor = offset + 1;
      let span;
      try { span = leb(true); } catch { continue; }
      if (span >= 0 && bytes[cursor] === 0xfc && bytes[cursor + 1] === 0x0a && bytes[cursor + 2] === 0 && bytes[cursor + 3] === 0) {
        entryCopyBytes.push(span);
      }
    }
    const hints = new Set();
    const largeCopies = [];
    for (let offset = entry; offset < end; offset++) {
      if (bytes[offset] !== 0x41) continue;
      cursor = offset + 1;
      let address;
      try { address = leb(true); } catch { continue; }
      if (address >= 8192 && bytes[cursor] === 0xfc && bytes[cursor + 1] === 0x0a && bytes[cursor + 2] === 0 && bytes[cursor + 3] === 0) {
        largeCopies.push({ offset: offset - entry, bytes: address });
      }
      const hint = location(address);
      if (hint) hints.add(hint);
    }
    console.log(JSON.stringify({ index, size, entryStackBytes, entryCopyBytes, largeCopies, locations: [...hints] }));
  }
  cursor = end;
}
