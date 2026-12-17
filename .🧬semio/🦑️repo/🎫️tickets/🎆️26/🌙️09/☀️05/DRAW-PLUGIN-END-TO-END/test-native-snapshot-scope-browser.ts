/** 🧪️ Runs the snapshot scope law through the production browser owner and independent SPB1 digests. */
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { blake3 } from "@noble/hashes/blake3.js";
import law from "./native-snapshot-scope-law.json";

const workspace = new URL("../../../../../../../", import.meta.url);
const { acceptSnapshotBlobPlan, readSnapshotBlobPage, registerSnapshotBlobActor, rememberSnapshotBlobRoots } =
  await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/snapshot-blob-owner.ts", workspace).href);
const rows = new Map<string, Uint8Array>();
const names = new Map<string, string>();
let next = new Uint8Array(32);
const pages = Math.ceil(law.size / 65480);
for (let index = pages - 1; index >= 0; index--) {
  const size = Math.min(65480, law.size - index * 65480);
  const bytes = new Uint8Array(56 + size);
  const header = new DataView(bytes.buffer);
  bytes.set(new TextEncoder().encode("SPB1"));
  header.setUint32(4, index);
  header.setUint32(8, pages);
  header.setBigUint64(12, BigInt(law.size));
  header.setUint32(20, size);
  bytes.set(next, 24);
  for (let at = 0; at < size; at++) bytes[at + 56] = (law.salt + index + at) % 256;
  next = Uint8Array.from(blake3(bytes));
  const digest = Buffer.from(next).toString("hex");
  names.set(index === 0 ? "root" : "next", digest);
  rows.set(digest, bytes);
}
const root = names.get("root")!;
const instance = "native-snapshot-scope-law";
const signal = new AbortController().signal;
const release = registerSnapshotBlobActor(instance, () => true, {
  async get(digest: string) { return rows.get(digest); },
  async put() { throw Error("snapshot reads are immutable"); },
});
const answers = [];
try {
  for (const step of law.steps) {
    const [action, ...args] = step;
    const expected = args.pop();
    let accepted = false;
    try {
      if (action === "learn") {
        assert.equal(args[0], "root");
        rememberSnapshotBlobRoots(instance, [{ version: 1, root, size: law.size, pages }]);
      } else if (action === "read") {
        const digest = names.get(String(args[0]))!;
        const actual = await readSnapshotBlobPage(instance, digest, signal);
        assert.equal(Buffer.from(blake3(actual)).toString("hex"), digest);
      } else {
        const [operation, ordinalOrRoot, ordinal] = args;
        const packet = action === "root" ? { kind: action, operation, ordinal, root, size: law.size, pages } :
          action === "complete" ? { kind: action, operation, roots: ordinalOrRoot } : { kind: action, operation };
        await acceptSnapshotBlobPlan(instance, JSON.stringify(packet), signal);
      }
      accepted = true;
    } catch (error) {
      if (error instanceof assert.AssertionError) throw error;
      if (expected) throw error;
    }
    assert.equal(accepted, expected, JSON.stringify(step));
    answers.push(accepted);
  }
  const output = join(import.meta.dir, "🗑️generated", "native-snapshot-scope");
  await mkdir(output, { recursive: true });
  await Bun.write(join(output, "browser.json"), JSON.stringify({ answers, roots: Object.fromEntries(names) }));
  for (const [name, digest] of names) await Bun.write(join(output, name + ".spb"), rows.get(digest)!);
  console.log("Snapshot scope browser laws:", answers.length);
} finally {
  release();
}
