import { test, expect } from "bun:test";
import { inputCommitLaneV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️commit-lane/🟦️.ts";
import type { LocalDocumentOwnerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧭️local-document-owner/🟦️.ts";

test("native commit plus projection does not wait for durable storage", async () => {
  const listeners = new Set<() => void>();
  const owner = { active: true, subscribeRetirement: () => () => {} } as unknown as LocalDocumentOwnerV1;
  let snapshot = { target: "host/doc/canvas/block", value: "base", revision: "1" };
  let finish!: (value: { kind: "applied"; inputSeq: number; commit: { operation: string; revision: string } }) => void;
  let durable = false;
  const task = inputCommitLaneV1(owner).submit({ read: () => snapshot, expected: "draft", active: () => true, subscribe: fn => { listeners.add(fn); return () => listeners.delete(fn); }, send: () => new Promise(resolve => { finish = resolve; }) });
  finish({ kind: "applied", inputSeq: 7, commit: { operation: "12", revision: "2" } });
  snapshot = { ...snapshot, value: "draft", revision: "2" }; for (const listener of listeners) listener();
  expect((await task).kind).toBe("applied");
  expect(durable).toBe(false);
  durable = true;
});
