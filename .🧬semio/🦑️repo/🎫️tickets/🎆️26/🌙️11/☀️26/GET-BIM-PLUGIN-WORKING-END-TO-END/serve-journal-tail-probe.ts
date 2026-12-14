import fs from "node:fs";
import path from "node:path";

const store = "/Volumes/semio-store/v1";
const snapshot = "/Volumes/semio-store/v1/snapshots/g1-m06/1797046781608-000000-g1-server.json";
const prefix = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve";
const descriptor = fs.openSync(snapshot, "r");
let coverage;
try {
  const size = fs.fstatSync(descriptor).size;
  const tail = Buffer.alloc(16384);
  const bytes = fs.readSync(descriptor, tail, 0, tail.length, size - tail.length);
  const text = tail.subarray(0, bytes).toString();
  const marker = text.lastIndexOf(',"cursors":');
  if (marker < 0) throw Error("Missing snapshot cursor table");
  coverage = JSON.parse("{" + text.slice(marker + 1)).cursors;
} finally {
  fs.closeSync(descriptor);
}

const origins = () => fs.readdirSync(store + "/origins", { withFileTypes: true })
  .filter(entry => entry.isDirectory() && /^g1-(?:m[0-9]+|server)$/.test(entry.name))
  .map(entry => entry.name).sort();
const readHeads = names => names.map(name => {
  const file = path.join(store, "origins", name, "head.json");
  try {
    const raw = fs.readFileSync(file, "utf8");
    const head = JSON.parse(raw);
    if (head.version !== 1 || !Number.isSafeInteger(head.segment) || !Number.isSafeInteger(head.bytes)
      || head.segment < 0 || head.bytes < 0 || !/^\d{13}-\d{6}-g1-(?:m\d+|server)$/.test(head.hlc)) {
      throw Error("Unrecognized head: " + name);
    }
    return { name, head };
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
    if (coverage[name]) throw Error("An origin covered by the snapshot has no current head: " + name);
    return { name, head: null };
  }
});

const names = origins();
const before = readHeads(names);
const prefixRows = [];
let segments = 0, journalBytes = 0, events = 0, changedOrigins = 0;
for (const { name, head } of before) {
  if (!head) continue;
  const saved = coverage[name] ?? { segment: 0, bytes: 0 };
  if (saved.segment > head.segment || (saved.segment === head.segment && saved.bytes > head.bytes)) {
    throw Error("Head regressed: " + name);
  }
  if (saved.segment === head.segment && saved.bytes === head.bytes) continue;
  if (head.segment - saved.segment > 16) throw Error("Evidence exceeds the bounded audit: " + name);
  changedOrigins++;
  for (let segment = saved.segment; segment <= head.segment; segment++) {
    const from = segment === saved.segment ? saved.bytes : 0;
    const filename = path.join(store, "origins", name, "segments", String(segment).padStart(12, "0") + ".jsonl");
    const fd = fs.openSync(filename, "r");
    try {
      const size = fs.fstatSync(fd).size;
      const limit = segment === head.segment ? head.bytes : size;
      if (limit > size || from > limit) throw Error("Journal span dropped: " + name);
      journalBytes += limit - from;
      if (++segments > 48 || journalBytes > 32 * 1024 * 1024) throw Error("Evidence exceeds the bounded audit");
      const b = Buffer.alloc(65536);
      let carried = Buffer.alloc(0);
      for (let offset = from; offset < limit;) {
        const obtained = fs.readSync(fd, b, 0, Math.min(b.length, limit - offset), offset);
        if (!obtained) throw Error("Short published segment: " + name);
        offset += obtained;
        const chunk = Buffer.concat([carried, b.subarray(0, obtained)]);
        let start = 0;
        for (let newline; (newline = chunk.indexOf(10, start)) >= 0; start = newline + 1) {
          if (start === newline) continue;
          const row = JSON.parse(chunk.toString("utf8", start, newline));
          if (row.version !== 1 || typeof row.path !== "string" || typeof row.hlc !== "string" ||
            !["put", "delete", "link"].includes(row.operation)) throw Error("Unexpected journal record: " + name);
          events++;
          if (row.path === prefix || row.path.startsWith(prefix + "/") || prefix.startsWith(row.path + "/")) {
            prefixRows.push({ origin: name, path: row.path, operation: row.operation, hlc: row.hlc, sha256: row.sha256 });
          }
        }
        carried = chunk.subarray(start);
        if (carried.length > 65536) throw Error("Unexpected journal record length");
      }
      if (carried.length) throw Error("Published cursor splits a journal record: " + name);
    } finally {
      fs.closeSync(fd);
    }
  }
}

if (JSON.stringify(names) !== JSON.stringify(origins()) || JSON.stringify(before) !== JSON.stringify(readHeads(names))) {
  throw Error("Journal heads advanced during observation");
}
export const evidence = { checkedAt: new Date().toISOString(), origins: names.length, changedOrigins, segments, journalBytes, events, prefixRows };
console.log(JSON.stringify(evidence));
