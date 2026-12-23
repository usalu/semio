/** 🫧️ Regenerates the hub blob CAS fixture; addresses come from @noble/hashes alone. Run with Bun from the repo root. */
import { writeFileSync } from "node:fs";
import { blake3 } from "../../../../../../../node_modules/@noble/hashes/blake3.js";

const pattern = (length: number, seed: number) => Uint8Array.from({ length }, (_, index) => (index * 31 + Math.floor(index / 251) + seed) % 256);
const address = (length: number, seed: number) => Buffer.from(blake3(pattern(length, seed))).toString("hex");
const blob = (name: string, length: number, seed: number) => ({ name, length, seed, address: address(length, seed) });

const blobs = [blob("tile", 65536, 1), blob("node", 100, 2), blob("late", 4096, 3), blob("oversize", 65537, 4), blob("empty", 0, 0)];
const step = (op: string, space: string, name: string, expect: string, usage: number, extra: object = {}) => ({ op, space, blob: name, expect, usage, ...extra });
const steps = [
  step("get", "space-a", "tile", "absent", 0),
  step("missing", "space-a", "tile", "missing", 0),
  step("put", "space-a", "tile", "sync.blob-mismatch", 0, { addressOf: "node" }),
  step("put", "space-a", "oversize", "sync.blob-size", 0),
  step("put", "space-a", "empty", "sync.blob-size", 0),
  step("put", "space-a", "tile", "cancelled", 0, { cancelled: true }),
  step("put", "space-a", "tile", "sync.blob-forbidden", 0, { write: false }),
  step("put", "space-a", "tile", "inserted", 65536),
  step("put", "space-a", "tile", "present", 65536),
  step("get", "space-a", "tile", "bytes", 65536),
  step("missing", "space-a", "tile", "held", 65536),
  step("missing", "space-a", "tile", "cancelled", 65536, { cancelled: true }),
  step("get", "space-b", "tile", "absent", 0),
  step("missing", "space-b", "tile", "missing", 0),
  step("get", "space-a", "tile", "absent", 65536, { read: false }),
  step("missing", "space-a", "tile", "missing", 65536, { read: false }),
  step("put", "space-a", "node", "inserted", 65636),
  step("put", "space-a", "late", "sync.storage-full", 65636),
  step("put", "space-a", "tile", "present", 65636),
  step("get", "space-a", "late", "absent", 65636),
  step("put", "space-b", "late", "inserted", 4096),
  step("get", "space-b", "late", "bytes", 4096),
];
const faults = {
  "sync.blob-forbidden": { en: "You are not allowed to add data to this space.", de: "Sie dürfen diesem Bereich keine Daten hinzufügen." },
  "sync.blob-size": { en: "This data block is empty or larger than 64 KiB.", de: "Dieser Datenblock ist leer oder grösser als 64 KiB." },
  "sync.blob-mismatch": { en: "The data does not match its address and was not stored.", de: "Die Daten passen nicht zu ihrer Adresse und wurden nicht gespeichert." },
  "sync.blob-batch": { en: "Too many data blocks were requested at once.", de: "Es wurden zu viele Datenblöcke auf einmal angefragt." },
  "sync.storage-full": { en: "Not enough storage for this change. Free space and try again.", de: "Nicht genug Speicherplatz für diese Änderung. Speicherplatz freigeben und erneut versuchen." },
  "sync.blob-store": { en: "The storage could not complete the request. Try again.", de: "Der Speicher konnte die Anfrage nicht abschliessen. Bitte erneut versuchen." },
};
const fixture = { version: 1, limits: { maximumBytes: 65536, queryMaximum: 1024 }, quotaBytes: 65636, blobs, steps, faults };
writeFileSync("🌎️hub/🗿️artifact-authority/🧪️tests/🧫️fixtures/🫧️artifact-blob-cas/🔣️.json", `${JSON.stringify(fixture, null, 2)}\n`);
