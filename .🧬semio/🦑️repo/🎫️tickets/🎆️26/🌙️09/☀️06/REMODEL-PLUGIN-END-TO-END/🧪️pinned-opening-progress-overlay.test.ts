import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { root, sourceOverlay, transform } from "./📜️pinned-opening-progress-overlay.mjs";
import { openingProgressPlugin } from "./📜️vite-opening-progress-config.mjs";

const paths = ["🧵️backbone-worker/📬️document-event-messages/🟦️.ts", "🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts", "🗃️browser-documents/🟦️.tsx"];

test("the exact pinned owner projects phase and rejects stale or aborted callbacks", async () => {
  const source = await Promise.all(paths.map((path) => readFile(join(root, path), "utf8")));
  expect(() => transform([source[0] + " ", ...source.slice(1)])).toThrow("hash mismatch");
  const output = transform(source);
  for (let i = 0; i < output.length; i++) new Bun.Transpiler({ loader: i === 2 ? "tsx" : "ts" }).transformSync(output[i]);
  const ownerBody = output[1].split('folderProgress: (phase: "transfer" | "load", completed: number, total: number) => {')[1]?.split('      },')[0];
  expect(ownerBody).toBeDefined();
  let current = true, aborted = false;
  const seen: { completed: number; total: number }[] = [];
  const publish = new Function("phase", "completed", "total", "current", "signal", "showLoad", ownerBody!);
  const call = (phase: string, done: number, total: number) => publish(phase, done, total, () => current, { aborted }, (status: { completed: number; total: number }) => seen.push(status));
  call("transfer", 5, 10);
  call("load", 12, 12);
  call("load", 13, 30);
  current = false;
  call("transfer", 9, 10);
  current = true;
  aborted = true;
  call("load", 14, 30);
  expect(seen).toEqual([{ completed: 5, total: 10 }, { completed: 12, total: 0 }, { completed: 13, total: 0 }]);
  expect(output[0]).toContain("current() && replacementCurrent() && !signal.aborted");
  expect(output[2]).toContain("data-semio-browser-document-action=\"cancel-opening\"");
});


test("the release overlay refuses drift and missing modules without modifying source", async () => {
  const inputs = await sourceOverlay(root);
  const plugin = openingProgressPlugin(inputs);
  const ctx = { error(message: string): never { throw new Error(message); } };
  plugin.buildStart();
  expect(plugin.transform.call(ctx, "unrelated", join(root, "unrelated.ts"))).toBe(null);
  expect(() => plugin.transform.call(ctx, inputs[0]!.original + " ", inputs[0]!.path)).toThrow("source changed");
  expect(() => plugin.buildEnd.call(ctx, undefined)).toThrow("matched 0 of 3");
  for (const input of inputs) {
    expect(plugin.transform.call(ctx, input.original, input.path)).toEqual({ code: input.code, map: null });
    expect(await readFile(input.path, "utf8")).toBe(input.original);
  }
  expect(() => plugin.buildEnd.call(ctx, undefined)).not.toThrow();
});
