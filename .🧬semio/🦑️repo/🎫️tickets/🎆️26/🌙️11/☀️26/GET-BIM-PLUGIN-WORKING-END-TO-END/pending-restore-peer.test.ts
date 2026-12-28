import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { keepPendingRestoresV1, pendingRestoresV1, pendingRestoreMatchesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🩹️pending-restores/🟦️.ts";

test("durable held bytes remain authorized only until changed", () => {
 const base = join(import.meta.dirname, "🗑️generated"); mkdirSync(base, { recursive: true }); const root = mkdtempSync(join(base, "pending-"));
 try {
  writeFileSync(join(root, "held.txt"), "original"); keepPendingRestoresV1(root, new Set(["held.txt"]));
  const record = JSON.parse(readFileSync(join(root, ".cache/f/pending-restores.json"), "utf8"));
  const hash = createHash("sha256").update("original").digest("hex");
  expect(new Ajv().validate({ type: "object", required: ["version", "rows"], properties: { version: { const: 1 }, rows: { type: "object", properties: { "held.txt": { const: hash } }, required: ["held.txt"] } } }, record)).toBe(true);
  expect(pendingRestoresV1(root)).toEqual(["held.txt"]); expect(pendingRestoreMatchesV1(root, "held.txt")).toBe(true);
  writeFileSync(join(root, "held.txt"), "changed"); expect(pendingRestoreMatchesV1(root, "held.txt")).toBe(false); expect(pendingRestoresV1(root)).toEqual([]);
 } finally { rmSync(root, { recursive: true, force: true }); }
});
