import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";

const rowBytes = 16;
const header = Buffer.from([0x53, 0x43, 0x46, 0x31, 16, 0, 0, 0]);
const sourceSha256 = "6f1f9c588eb4a5c718d9e8f93b782685e5c7fec872cf05e8e6878053599e09bb";
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
const scalar = (value) => Number.isInteger(value) && value >= 0 && value <= 0x10ffff && !(value >= 0xd800 && value <= 0xdfff);

/** 🧬 Encodes the pinned Unicode common and full mappings as sorted scalar rows. */
export function encodeCaseFoldSource(source) {
  if (hash(source) !== sourceSha256) throw Error("Unexpected Unicode source digest");
  const rows = new Map();
  for (const line of source.toString("utf8").split("\n")) {
    const [code, status, mapping] = line.split("#", 1)[0].split(";").map((part) => part.trim());
    if (status !== "C" && status !== "F") continue;
    const point = Number.parseInt(code, 16);
    const output = mapping.split(" ").map((item) => Number.parseInt(item, 16));
    if (!scalar(point) || rows.has(point) || output.length > 3 || !output.every((point) => point !== 0 && scalar(point))) {
      throw Error("Invalid full case-fold row");
    }
    rows.set(point, output);
  }
  const table = Buffer.alloc(12 + rowBytes * rows.size);
  header.copy(table);
  table.writeUInt32BE(rows.size, 8);
  let at = 12;
  for (const [source, target] of [...rows].sort(([first], [second]) => first - second)) {
    table.writeUInt32BE(source, at);
    target.forEach((point, index) => table.writeUInt32BE(point, at + 4 + 4 * index));
    at += rowBytes;
  }
  return { table, receipt: { version: "16.0.0", sourceSha256, sourceBytes: source.length, rows: rows.size, rowBytes, tableSha256: hash(table), tableBytes: table.length } };
}

/** 🔎 Issues a lookup only after validating the complete immutable table. */
export function caseFolder(bytes) {
  const table = Buffer.from(bytes);
  if (table.length < 28 || !table.subarray(0, header.length).equals(header)) throw Error("Invalid case-fold header");
  const count = table.readUInt32BE(8);
  if (count < 1 || count > 0xffff || table.length !== 12 + count * rowBytes) throw Error("Invalid case-fold extent");
  const pointAt = (row) => table.readUInt32BE(12 + row * rowBytes);
  let prior = -1;
  for (let row = 0; row < count; row++) {
    const at = 12 + row * rowBytes;
    const point = pointAt(row), first = table.readUInt32BE(at + 4), second = table.readUInt32BE(at + 8), third = table.readUInt32BE(at + 12);
    if (point <= prior || !scalar(point) || first === 0 || !scalar(first) || !scalar(second) || !scalar(third) || (second === 0 && third !== 0)) {
      throw Error("Invalid case-fold mapping");
    }
    prior = point;
  }
  return (value) => [...value].map((character) => {
    const point = character.codePointAt(0);
    let first = 0, end = count;
    while (first < end) {
      const middle = Math.floor((first + end) / 2);
      if (pointAt(middle) < point) first = middle + 1;
      else end = middle;
    }
    if (first === count || pointAt(first) !== point) return character;
    const at = 12 + first * rowBytes;
    return String.fromCodePoint(...[4, 8, 12].map((offset) => table.readUInt32BE(at + offset)).filter(Boolean));
  }).join("");
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [, , source, target] = process.argv;
  if (!source || !target) throw Error("Pass the pinned CaseFolding input and a new binary target");
  const { table, receipt } = encodeCaseFoldSource(await readFile(source));
  await writeFile(target, table, { flag: "wx" });
  console.log(JSON.stringify(receipt));
}
