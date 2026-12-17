import { expect, test } from "bun:test";
import Ajv from "ajv";
import law from "./archive-blob-plan-contract.json";

const workspace = new URL("../../../../../../../", import.meta.url);
const { beginArchiveBlobPlan } = await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📦️portable/🗺️blob-plan/🟦️.ts", workspace).href);
const schema = await Bun.file(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📦️portable/🗺️blob-plan/🧬️schema/🔣️.json", workspace)).json();

test("archive blob plan packets agree with the independent schema", () => {
  const ajv = new Ajv({ strict: true });
  const check = ajv.compile(schema);
  for (const packet of law.valid) expect(check(packet)).toBe(true);
  for (const packet of law.invalid) expect(check(packet)).toBe(false);
});

test("only the exact operation can sequence first-seen roots and release their verified plan", async () => {
  const signal = new AbortController().signal;
  const [first, second, complete] = law.valid;
  let admitted: readonly unknown[] | undefined;
  let current = true;
  const plan = beginArchiveBlobPlan(() => law.operation, () => current, async (roots: readonly unknown[]) => { admitted = roots; });
  for (const entry of law.semantic) await expect(plan.accept(JSON.stringify(entry.request), signal)).rejects.toThrow(entry.error);
  expect(admitted).toBeUndefined();
  await plan.accept(JSON.stringify(first), signal);
  await plan.accept(JSON.stringify(first), signal);
  await expect(plan.accept(JSON.stringify({ ...second, root: first!.root }), signal)).rejects.toThrow("archive.blob-plan.duplicate");
  expect(admitted).toBeUndefined();
  await plan.accept(JSON.stringify(second), signal);
  await plan.accept(JSON.stringify(complete), signal);
  expect(admitted).toEqual([
    { version: 1, root: first!.root, size: first!.size, pages: first!.pages },
    { version: 1, root: second!.root, size: second!.size, pages: second!.pages },
  ]);
  expect(plan.complete()).toBe(true);
  current = false;
  await expect(plan.accept(JSON.stringify(complete), signal)).rejects.toThrow("archive.blob-plan.retired");
});

test("retiring the candidate while staging its closure never completes the plan", async () => {
  let current = true;
  const signal = new AbortController().signal;
  const plan = beginArchiveBlobPlan(() => law.operation, () => current, async () => { current = false; });
  await expect(plan.accept(JSON.stringify({ kind: "complete", operation: law.operation, roots: 0 }), signal)).rejects.toThrow("archive.blob-plan.retired");
  expect(plan.complete()).toBe(false);
});
